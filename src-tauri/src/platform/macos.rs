use crate::automation::Track;
use std::path::{Path, PathBuf};
use std::process::Command;

fn osascript(script: &str) -> Option<String> {
    let output = Command::new("osascript").args(["-e", script]).output().ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}

pub fn now_playing() -> Option<Track> {
    for (app, bundle) in [("Spotify", "/Applications/Spotify.app"), ("Music", "/System/Applications/Music.app")] {
        // Naming an app that is not installed would make AppleScript ask where it is.
        if !Path::new(bundle).exists() {
            continue;
        }
        let script = format!(
            "if application \"{app}\" is running then\ntell application \"{app}\"\nif player state is playing then return (name of current track) & linefeed & (artist of current track)\nend tell\nend if\nreturn \"\""
        );
        let Some(text) = osascript(&script) else { continue };
        if let Some((title, artist)) = text.split_once('\n') {
            return Some(Track { app: app.into(), title: title.into(), artist: artist.into() });
        }
    }
    None
}

pub fn volume() -> Option<u8> {
    osascript("output volume of (get volume settings)")?.parse().ok()
}

pub fn set_volume(level: u8) {
    osascript(&format!("set volume output volume {level}"));
}

/// Shortcuts live in the Shortcuts app, so there is no folder to prepare.
pub fn init(_folder: PathBuf) {}

pub fn shortcuts() -> Vec<String> {
    let output = Command::new("shortcuts").arg("list").output().ok();
    output.map_or_else(Vec::new, |o| String::from_utf8_lossy(&o.stdout).lines().map(String::from).collect())
}

pub fn run_shortcut(name: String) {
    std::thread::spawn(move || match name.strip_prefix(super::actions::PREFIX) {
        Some(id) => super::actions::run(id),
        None => {
            let _ = Command::new("shortcuts").arg("run").arg(name).status();
        }
    });
}

pub fn open_shortcuts() {
    let _ = Command::new("open").args(["-a", "Shortcuts"]).spawn();
}

fn jxa(expression: &str) -> Option<String> {
    let script = format!("ObjC.import('AppKit'); {expression}");
    let output = Command::new("osascript").args(["-l", "JavaScript", "-e", &script]).output().ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Needs no permission, unlike asking System Events.
pub fn front_app() -> Option<String> {
    jxa("$.NSWorkspace.sharedWorkspace.frontmostApplication.localizedName.js")
}

pub fn running_apps() -> Vec<String> {
    let list = jxa("$.NSWorkspace.sharedWorkspace.runningApplications.js.filter((a) => a.activationPolicy == 0).map((a) => a.localizedName.js).join('\\n')");
    list.map_or_else(Vec::new, |text| text.lines().map(String::from).collect())
}

/// Spoken through the current output, which is normally the earbuds.
pub fn announce(text: String, language: &'static str) {
    let voice = match language {
        "en" => "Samantha",
        "de" => "Anna",
        "fr" => "Thomas",
        "es" => "Mónica",
        _ => "Yelda",
    };
    std::thread::spawn(move || {
        // A voice that was removed falls back to the system one.
        let spoken = Command::new("say").args(["-v", voice, &text]).status();
        if !spoken.is_ok_and(|s| s.success()) {
            let _ = Command::new("say").arg(&text).status();
        }
    });
}
