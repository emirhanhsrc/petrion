//! The ready-made actions that have a Windows equivalent, as PowerShell. Also
//! compiled for tests on other systems, to keep it in step with the catalog.
#![cfg_attr(not(windows), allow(dead_code))]

pub const PREFIX: &str = "perion:";

const BROWSERS: &[&str] = &["chrome", "msedge", "brave", "firefox"];
const CHROMIUM: &[&str] = &["chrome", "msedge", "brave"];

/// Defines `Press`, which holds the given virtual keys down together.
const KEYBOARD: &str = r#"Add-Type -Namespace Perion -Name Keys -MemberDefinition '[DllImport("user32.dll")] public static extern void keybd_event(byte key, byte scan, uint flags, System.UIntPtr extra);'
function Press([byte[]]$codes) {
  foreach ($c in $codes) { [Perion.Keys]::keybd_event($c, 0, 0, [UIntPtr]::Zero) }
  [array]::Reverse($codes)
  foreach ($c in $codes) { [Perion.Keys]::keybd_event($c, 0, 2, [UIntPtr]::Zero) }
}
"#;

pub enum Action {
    Script(&'static str),
    Keys(&'static [u8]),
    /// Keys for the front app, only if its process is one of these.
    Browser(&'static [&'static str], &'static [u8]),
}
use Action::*;

const CTRL: u8 = 0x11;
const SHIFT: u8 = 0x10;
const WIN: u8 = 0x5B;

pub fn action(id: &str) -> Option<Action> {
    Some(match id {
        "lock" => Script("rundll32.exe user32.dll,LockWorkStation"),
        "sleep" => Script("Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.Application]::SetSuspendState('Suspend', $false, $false)"),
        "mute" => Keys(&[0xAD]),
        "screenshot" => Keys(&[WIN, SHIFT, b'S']),
        "show_desktop" => Keys(&[WIN, b'D']),
        "calculator" => Script("Start-Process calc.exe"),
        "clipboard" => Keys(&[WIN, b'V']),
        "screen_record" => Keys(&[WIN, SHIFT, b'R']),
        "new_tab" => Browser(BROWSERS, &[CTRL, b'T']),
        "private_window" => Browser(CHROMIUM, &[CTRL, SHIFT, b'N']),
        "downloads" => Script("Start-Process shell:Downloads"),
        "close_tab" => Browser(BROWSERS, &[CTRL, b'W']),
        "google" => Script("Start-Process https://www.google.com"),
        "reload" => Browser(BROWSERS, &[CTRL, b'R']),
        "vscode" => Script("Start-Process code -WindowStyle Hidden"),
        "terminal" => Script("Start-Process powershell.exe"),
        "music_play" | "music_pause" => Keys(&[0xB3]),
        "track_next" => Keys(&[0xB0]),
        "track_previous" => Keys(&[0xB1]),
        "volume_up" => Keys(&[0xAF]),
        "youtube" => Script("Start-Process https://www.youtube.com"),
        _ => return None,
    })
}

pub const FRONT_APP: &str = r#"Add-Type -Namespace Perion -Name Window -MemberDefinition '[DllImport("user32.dll")] public static extern System.IntPtr GetForegroundWindow(); [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(System.IntPtr window, out uint id);'
$id = 0
[void][Perion.Window]::GetWindowThreadProcessId([Perion.Window]::GetForegroundWindow(), [ref]$id)
(Get-Process -Id $id).ProcessName"#;

pub const RUNNING_APPS: &str =
    "Get-Process | Where-Object { $_.MainWindowTitle } | Select-Object -ExpandProperty ProcessName -Unique";

#[cfg(windows)]
pub fn powershell(script: &str) -> Option<String> {
    use std::os::windows::process::CommandExt;
    let output = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(0x0800_0000) // no console window
        .output()
        .ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}

#[cfg(windows)]
pub fn run(id: &str) {
    let press = |codes: &[u8]| {
        let list = codes.iter().map(u8::to_string).collect::<Vec<_>>().join(",");
        powershell(&format!("{KEYBOARD}Press @({list})"));
    };
    match action(id) {
        Some(Script(script)) => {
            powershell(script);
        }
        Some(Keys(codes)) => press(codes),
        Some(Browser(allowed, codes)) => {
            let front = powershell(FRONT_APP).unwrap_or_default().to_lowercase();
            if allowed.contains(&front.as_str()) {
                press(codes);
            }
        }
        None => {}
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_action_offered_on_windows_exists() {
        let catalog = include_str!("../../../src/lib/actions.js");
        let list = catalog.split_once("WINDOWS_ACTIONS = new Set([").unwrap().1.split_once("]);").unwrap().0;
        let ids: Vec<&str> = list.split('\'').skip(1).step_by(2).collect();
        assert_eq!(ids.len(), 22);
        for id in ids {
            assert!(super::action(id).is_some(), "{id}");
        }
    }
}
