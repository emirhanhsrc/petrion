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

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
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
        let shortcut = if now < before {
            memory.config.on_remove.clone()
        } else if now == 2 && before < 2 {
            memory.config.on_wear.clone()
        } else {
            None
        };
        if let Some(name) = shortcut {
            platform::run_shortcut(name);
        }
    }
    memory.worn = worn;

    let (up, down) = (state.swipes_up, state.swipes_down);
    let steps = up.saturating_sub(memory.swipes.0) as f32 - down.saturating_sub(memory.swipes.1) as f32;
    memory.swipes = (up, down);
    if state.link != Link::Connected || !memory.config.hold_switches_mode {
        memory.control = false;
    }
    if steps != 0.0 {
        let (acts, shortcut) = if memory.config.hold_switches_mode {
            let custom = if steps > 0.0 { &memory.config.control_up } else { &memory.config.control_down };
            (memory.control, custom.clone())
        } else {
            (memory.config.swipe_brightness, None)
        };
        match shortcut {
            _ if !acts => {}
            Some(name) => platform::run_shortcut(name),
            None => {
                transport::step_brightness(steps * BRIGHTNESS_STEP);
            }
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
        platform::announce(i18n::t(if memory.control { "Kontrol modu" } else { "Ses modu" }), i18n::code());
        restore_mode(app, state.touch.previous_mode);
        return;
    }
    let Some(name) = memory.config.on_hold.clone() else { return };
    platform::run_shortcut(name);
    if memory.config.hold_keeps_mode {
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
    fn song_rule_beats_artist_rule() {
        let rule = |kind, title: &str, eq| Rule { kind, artist: "Sezen".into(), title: title.into(), eq: Some(eq), volume: None };
        let rules = [rule(Match::Artist, "", 1), rule(Match::Track, "Firuze", 2)];
        let track = |title: &str| Track { app: "Music".into(), title: title.into(), artist: "sezen".into() };
        assert_eq!(matching(&rules, &track("firuze")).unwrap().eq, Some(2));
        assert_eq!(matching(&rules, &track("Gülümse")).unwrap().eq, Some(1));
        assert!(matching(&rules, &Track { artist: "Other".into(), ..track("Firuze") }).is_none());
    }
}
