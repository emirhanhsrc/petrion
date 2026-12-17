//! Mac-side rules: what to do when a song starts, or when the earbuds report a
//! touch or a wear change.

use crate::i18n;
use crate::platform;
use perion_lib::device::{Action, Handle, Link, Snapshot};
use perion_lib::protocol::features::Setting;
use perion_lib::transport;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

const POLL: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Match {
    Track,
    Artist,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    pub kind: Match,
    pub artist: String,
    #[serde(default)]
    pub title: String,
    pub eq: Option<u8>,
    pub volume: Option<u8>,
}

/// Replaces what a trigger does while `app` is the front app.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppRule {
    /// The `Config` field it overrides, such as `on_hold`.
    pub trigger: String,
    pub app: String,
    pub action: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub app_rules: Vec<AppRule>,
    /// Off by default: reading the player asks for automation permission.
    pub songs: bool,
    pub rules: Vec<Rule>,
    /// Names of macOS Shortcuts.
    pub on_hold: Option<String>,
    pub on_remove: Option<String>,
    pub on_wear: Option<String>,
    /// Put the noise mode back after a hold, so it acts purely as a button.
    pub hold_keeps_mode: bool,
    /// Swiping on an earbud also changes the screen brightness.
    pub swipe_brightness: bool,
    /// A hold flips between sound mode and control mode. Swipes only act on the
    /// Mac in control mode.
    pub hold_switches_mode: bool,
    /// Shortcuts for swiping in control mode; brightness when unset.
    pub control_up: Option<String>,
    pub control_down: Option<String>,
}
/// One swipe step, the size of one brightness key press.
const BRIGHTNESS_STEP: f32 = 1.0 / 16.0;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Track {
    pub app: String,
    pub title: String,
    pub artist: String,
}

/// Cancels out what swipes do to the loudness. The earbuds change their own
/// volume before they tell us, so the computer's volume moves the other way.
#[derive(Default)]
struct Counter {
    base: i32,
    levels: i32,
    last: Option<i32>,
}

impl Counter {
    fn target(&mut self, current: i32, levels: i32) -> u8 {
        match self.last {
            None => self.base = current,
            // The user moved the volume themselves: keep their change.
            Some(last) if (current - last).abs() > 2 => self.base += current - last,
            Some(_) => {}
        }
        self.levels += levels;
        // Counted from the base, so hitting 0 or 100 does not cause drift.
        let step = f64::from(self.levels) * 100.0 / 15.0;
        let target = (self.base - step.round() as i32).clamp(0, 100);
        self.last = Some(target);
        target as u8
    }
}

/// `Some(levels)` after a swipe in control mode, `None` when the mode ends.
fn counter_volume(change: Option<i32>) {
    static WORKER: std::sync::OnceLock<std::sync::mpsc::Sender<Option<i32>>> = std::sync::OnceLock::new();
    let worker = WORKER.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel::<Option<i32>>();
        // One thread, so quick swipes cannot read and write the volume over each other.
        std::thread::spawn(move || {
            let mut counter = Counter::default();
            for message in rx {
                match message {
                    None => counter = Counter::default(),
                    Some(levels) => {
                        if let Some(current) = platform::volume() {
                            platform::set_volume(counter.target(current.into(), levels));
                        }
                    }
                }
            }
        });
        tx
    });
    let _ = worker.send(change);
}

fn choose(rules: &[AppRule], front: Option<&str>, default: Option<String>) -> Option<String> {
    let front = front.map(str::to_lowercase);
    let rule = rules.iter().find(|r| Some(r.app.to_lowercase()) == front);
    rule.map(|r| r.action.clone()).or(default)
}

/// Runs what `trigger` is bound to for the front app, else `otherwise`. Returns
/// false when nothing at all is bound to it.
fn fire(config: &Config, trigger: &str, otherwise: impl FnOnce() + Send + 'static) -> bool {
    let default = match trigger {
        "on_hold" => config.on_hold.clone(),
        "on_remove" => config.on_remove.clone(),
        "on_wear" => config.on_wear.clone(),
        "control_up" => config.control_up.clone(),
        "control_down" => config.control_down.clone(),
        _ => None,
    };
    let rules: Vec<AppRule> = config.app_rules.iter().filter(|r| r.trigger == trigger).cloned().collect();
    let bound = default.is_some() || !rules.is_empty();
    // Asking for the front app takes a moment; keep it off the device thread.
    std::thread::spawn(move || {
        let front = if rules.is_empty() { None } else { platform::front_app() };
        match choose(&rules, front.as_deref(), default) {
            Some(name) => platform::run_shortcut(name),
            None => otherwise(),
        }
    });
    bound
}

/// A rule for this exact song wins over one for its artist.
fn matching<'a>(rules: &'a [Rule], track: &Track) -> Option<&'a Rule> {
    let same = |a: &str, b: &str| a.to_lowercase() == b.to_lowercase();
    rules
        .iter()
        .find(|r| r.kind == Match::Track && same(&r.artist, &track.artist) && same(&r.title, &track.title))
        .or_else(|| rules.iter().find(|r| r.kind == Match::Artist && same(&r.artist, &track.artist)))
}

/// What was set before the first rule took over, to go back to afterwards.
#[derive(Default, Clone, Copy)]
struct Baseline {
    eq: Option<u8>,
    volume: Option<u8>,
}

#[derive(Default)]
struct Memory {
    config: Config,
    track: Option<Track>,
    baseline: Baseline,
    touches: u32,
    swipes: (u32, u32),
    swipe_volume: i32,
    worn: Option<usize>,
    control: bool,
}

#[derive(Default)]
pub struct Automation(Mutex<Memory>);

fn path(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().app_config_dir().ok()?.join("automation.json"))
}

/// Ramps rather than jumps, so a loud rule never hits the ears at once.
fn set_volume(target: u8) {
    let target = target.min(100) as i32;
    let start = platform::volume().map_or(target, i32::from);
    for step in 1..=4 {
        let level = start + (target - start) * step / 4;
        platform::set_volume(level as u8);
        std::thread::sleep(Duration::from_millis(120));
    }
}

fn apply_eq(device: &Handle, id: u8) {
    if device.snapshot().data.eq.is_some_and(|eq| eq.current != id) {
        if let Err(error) = device.perform(Action::Set { setting: Setting::EqSelect { id } }) {
            eprintln!("automation equalizer: {error}");
        }
    }
}

fn restore_mode(app: &AppHandle, mode: u8) {
    let app = app.clone();
    // Not from the device callback: it runs on the thread that would do the work.
    std::thread::spawn(move || {
        let device = app.state::<Handle>().inner().clone();
        let _ = device.perform(Action::Set { setting: Setting::AncMode { mode } });
    });
}

/// Called when the playing song changes.
fn on_track(app: &AppHandle, track: Option<&Track>) {
    let device = app.state::<Handle>().inner().clone();
    if device.snapshot().link != Link::Connected {
        return;
    }
    let automation = app.state::<Automation>();
    let (eq, level) = {
        let mut memory = automation.0.lock().unwrap();
        let rule = track.and_then(|t| matching(&memory.config.rules, t)).cloned();
        let mut pick = |wanted: Option<u8>, saved: fn(&mut Baseline) -> &mut Option<u8>, current: Option<u8>| {
            let slot = saved(&mut memory.baseline);
            match wanted {
                Some(value) => {
                    *slot = slot.or(current);
                    Some(value)
                }
                None => slot.take(),
            }
        };
        let current_eq = device.snapshot().data.eq.map(|e| e.current);
        let eq = pick(rule.as_ref().and_then(|r| r.eq), |b| &mut b.eq, current_eq);
        let wanted = rule.as_ref().and_then(|r| r.volume);
        let current_volume = wanted.and_then(|_| platform::volume());
        (eq, pick(wanted, |b| &mut b.volume, current_volume))
    };
    if let Some(id) = eq {
        apply_eq(&device, id);
    }
    if let Some(level) = level {
        set_volume(level);
    }
}

/// Called on every device update.
pub fn observe(app: &AppHandle, state: &Snapshot) {
    let automation = app.state::<Automation>();
    let mut memory = automation.0.lock().unwrap();
    let worn = state.data.wear.as_ref().map(|w| w.left as usize + w.right as usize);
    if let (Some(before), Some(now)) = (memory.worn, worn) {
        if now < before {
            fire(&memory.config, "on_remove", || {});
        } else if now == 2 && before < 2 {
            fire(&memory.config, "on_wear", || {});
        }
    }
    memory.worn = worn;

    let (up, down) = (state.swipes_up, state.swipes_down);
    let steps = up.saturating_sub(memory.swipes.0) as f32 - down.saturating_sub(memory.swipes.1) as f32;
    memory.swipes = (up, down);
    let levels = state.swipe_volume - memory.swipe_volume;
    memory.swipe_volume = state.swipe_volume;
    if state.link != Link::Connected || !memory.config.hold_switches_mode {
        if memory.control {
            counter_volume(None);
        }
        memory.control = false;
    }
    if memory.control && levels != 0 {
        counter_volume(Some(levels));
    }
    if steps != 0.0 {
        let brightness = move || {
            transport::step_brightness(steps * BRIGHTNESS_STEP);
        };
        if memory.config.hold_switches_mode {
            if memory.control {
                fire(&memory.config, if steps > 0.0 { "control_up" } else { "control_down" }, brightness);
            }
        } else if memory.config.swipe_brightness {
            brightness();
        }
    }

    let count = state.touch.count;
    let fresh = count > memory.touches;
    memory.touches = count;
    if !fresh {
        return;
    }
    if memory.config.hold_switches_mode {
        memory.control = !memory.control;
        counter_volume(None);
        platform::announce(i18n::t(if memory.control { "Kontrol modu" } else { "Ses modu" }), i18n::code());
        restore_mode(app, state.touch.previous_mode);
        return;
    }
    if fire(&memory.config, "on_hold", || {}) && memory.config.hold_keeps_mode {
        restore_mode(app, state.touch.previous_mode);
    }
}

pub fn start(app: &AppHandle) {
    if let Ok(folder) = app.path().app_config_dir() {
        platform::init(folder.join("shortcuts"));
    }
    let config = path(app)
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    app.state::<Automation>().0.lock().unwrap().config = config;
    let app = app.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(POLL);
        let enabled = app.state::<Automation>().0.lock().unwrap().config.songs;
        let track = if enabled { platform::now_playing() } else { None };
        let changed = {
            let automation = app.state::<Automation>();
            let mut memory = automation.0.lock().unwrap();
            let changed = memory.track != track;
            memory.track = track.clone();
            changed
        };
        if changed {
            let _ = app.emit("track", &track);
            on_track(&app, track.as_ref());
        }
    });
}

#[derive(Serialize)]
pub struct View {
    config: Config,
    track: Option<Track>,
}

#[tauri::command]
pub fn get_automation(automation: State<Automation>) -> View {
    let memory = automation.0.lock().unwrap();
    View { config: memory.config.clone(), track: memory.track.clone() }
}

#[tauri::command]
pub async fn set_automation(app: AppHandle, config: Config) -> Result<(), String> {
    let path = path(&app).ok_or_else(|| i18n::t("Ayar klasörü bulunamadı."))?;
    std::fs::create_dir_all(path.parent().ok_or_else(|| i18n::t("Ayar klasörü bulunamadı."))?).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())?;
    let track = {
        let automation = app.state::<Automation>();
        let mut memory = automation.0.lock().unwrap();
        memory.config = config;
        memory.track.clone()
    };
    // A new rule for the song already playing should take effect now.
    tauri::async_runtime::spawn_blocking(move || on_track(&app, track.as_ref()))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn list_shortcuts() -> Vec<String> {
    tauri::async_runtime::spawn_blocking(platform::shortcuts).await.unwrap_or_default()
}

#[tauri::command]
pub async fn list_apps() -> Vec<String> {
    let mut apps = tauri::async_runtime::spawn_blocking(platform::running_apps).await.unwrap_or_default();
    apps.sort_by_key(|name| name.to_lowercase());
    apps
}

#[tauri::command]
pub fn open_shortcuts() {
    platform::open_shortcuts();
}

#[tauri::command]
pub fn test_shortcut(name: String) {
    platform::run_shortcut(name);
}

#[tauri::command]
pub async fn output_volume() -> Option<u8> {
    tauri::async_runtime::spawn_blocking(platform::volume).await.ok().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn front_app_rule_beats_the_default() {
        let rules = [AppRule { trigger: "on_hold".into(), app: "Google Chrome".into(), action: "perion:new_tab".into() }];
        let pick = |front| choose(&rules, front, Some("perion:mute".into()));
        assert_eq!(pick(Some("google chrome")).as_deref(), Some("perion:new_tab"));
        assert_eq!(pick(Some("Code")).as_deref(), Some("perion:mute"));
        assert_eq!(pick(None).as_deref(), Some("perion:mute"));
        assert_eq!(choose(&rules, Some("Code"), None), None);
    }

    #[test]
    fn swipes_are_cancelled_out() {
        let mut counter = Counter::default();
        assert_eq!(counter.target(70, -1), 77);
        assert_eq!(counter.target(77, -2), 90);
        assert_eq!(counter.target(90, -3), 100);
        // Back to where it started, although the top was hit on the way.
        assert_eq!(counter.target(100, 6), 70);
        // A change made by hand is kept.
        assert_eq!(counter.target(50, 0), 50);
    }

    #[test]
    fn song_rule_beats_artist_rule() {
        let rule = |kind, title: &str, eq| Rule { kind, artist: "Sezen".into(), title: title.into(), eq: Some(eq), volume: None };
        let rules = [rule(Match::Artist, "", 1), rule(Match::Track, "Firuze", 2)];
        let track = |title: &str| Track { app: "Music".into(), title: title.into(), artist: "sezen".into() };
        assert_eq!(matching(&rules, &track("firuze")).unwrap().eq, Some(2));
        assert_eq!(matching(&rules, &track("Gülümse")).unwrap().eq, Some(1));
        assert!(matching(&rules, &Track { artist: "Other".into(), ..track("Firuze") }).is_none());
    }
}
