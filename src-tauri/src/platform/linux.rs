pub use super::folder::{init, shortcuts};
use super::folder::{folder, resolve};
use crate::automation::Track;
use std::process::Command;

fn read(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).env("LC_ALL", "C").output().ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Any MPRIS player, through `playerctl`.
pub fn now_playing() -> Option<Track> {
    if read("playerctl", &["status"])? != "Playing" {
        return None;
    }
    let text = read("playerctl", &["metadata", "--format", "{{playerName}}\t{{title}}\t{{artist}}"])?;
    let mut parts = text.splitn(3, '\t');
    let (app, title, artist) = (parts.next()?, parts.next()?, parts.next().unwrap_or_default());
    Some(Track { app: app.into(), title: title.into(), artist: artist.into() })
}

pub fn volume() -> Option<u8> {
    let text = read("pactl", &["get-sink-volume", "@DEFAULT_SINK@"])?;
    let percent = text.split('%').next()?.rsplit(' ').next()?;
    percent.parse().ok()
}

pub fn set_volume(level: u8) {
    let _ = Command::new("pactl").args(["set-sink-volume", "@DEFAULT_SINK@", &format!("{level}%")]).status();
}

/// There is no portable way to ask for this, so per-app rules never match here.
pub fn front_app() -> Option<String> {
    None
}

pub fn running_apps() -> Vec<String> {
    Vec::new()
}

/// Executable files run directly; anything else opens in its default app.
pub fn run_shortcut(name: String) {
    use std::os::unix::fs::PermissionsExt;
    let Some(path) = resolve(&name) else { return };
    std::thread::spawn(move || {
        let executable = path.metadata().is_ok_and(|m| m.permissions().mode() & 0o111 != 0);
        let mut command = if executable { Command::new(&path) } else { Command::new("xdg-open") };
        if !executable {
            command.arg(&path);
        }
        let _ = command.status();
    });
}

pub fn open_shortcuts() {
    if let Some(path) = folder() {
        let _ = Command::new("xdg-open").arg(path).spawn();
    }
}

pub fn announce(text: String, language: &'static str) {
    std::thread::spawn(move || {
        let spoken = Command::new("spd-say").args(["-l", language, "-w", &text]).status();
        if !spoken.is_ok_and(|s| s.success()) {
            let _ = Command::new("espeak-ng").args(["-v", language, &text]).status();
        }
    });
}
