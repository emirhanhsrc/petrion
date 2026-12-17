pub use super::folder::{init, shortcuts};
use super::folder::{folder, resolve};
use crate::automation::Track;
use std::os::windows::process::CommandExt;
use std::process::Command;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};

const NO_WINDOW: u32 = 0x0800_0000;

/// Whatever Windows shows in its media controls.
pub fn now_playing() -> Option<Track> {
    let session = Manager::RequestAsync().ok()?.join().ok()?.GetCurrentSession().ok()?;
    if session.GetPlaybackInfo().ok()?.PlaybackStatus().ok()? != Status::Playing {
        return None;
    }
    let media = session.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
    Some(Track {
        app: session.SourceAppUserModelId().ok()?.to_string(),
        title: media.Title().ok()?.to_string(),
        artist: media.Artist().ok()?.to_string(),
    })
}

fn endpoint() -> windows::core::Result<IAudioEndpointVolume> {
    // SAFETY: standard COM activation; repeated initialisation is harmless.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        devices.GetDefaultAudioEndpoint(eRender, eConsole)?.Activate(CLSCTX_ALL, None)
    }
}

pub fn volume() -> Option<u8> {
    // SAFETY: the interface is alive for the call.
    let level = unsafe { endpoint().ok()?.GetMasterVolumeLevelScalar() }.ok()?;
    Some((level * 100.0).round() as u8)
}

pub fn set_volume(level: u8) {
    if let Ok(endpoint) = endpoint() {
        // SAFETY: the interface is alive for the call; no event context.
        let _ = unsafe { endpoint.SetMasterVolumeLevelScalar(f32::from(level) / 100.0, std::ptr::null()) };
    }
}

pub fn front_app() -> Option<String> {
    super::actions_windows::powershell(super::actions_windows::FRONT_APP)
}

pub fn running_apps() -> Vec<String> {
    let list = super::actions_windows::powershell(super::actions_windows::RUNNING_APPS);
    list.map_or_else(Vec::new, |text| text.lines().map(|l| l.trim().to_string()).collect())
}

pub fn run_shortcut(name: String) {
    if let Some(id) = name.strip_prefix(super::actions_windows::PREFIX) {
        let id = id.to_string();
        std::thread::spawn(move || super::actions_windows::run(&id));
        return;
    }
    let Some(path) = resolve(&name) else { return };
    // Explorer opens a file the way a double click would.
    let _ = Command::new("explorer").arg(path).spawn();
}

pub fn open_shortcuts() {
    if let Some(path) = folder() {
        let _ = Command::new("explorer").arg(path).spawn();
    }
}

pub fn announce(text: String, language: &'static str) {
    let text = text.replace('\'', "''");
    let script = format!(
        "Add-Type -AssemblyName System.Speech;\
         $s=New-Object System.Speech.Synthesis.SpeechSynthesizer;\
         $v=$s.GetInstalledVoices() | Where-Object {{ $_.VoiceInfo.Culture.TwoLetterISOLanguageName -eq '{language}' }} | Select-Object -First 1;\
         if ($v) {{ $s.SelectVoice($v.VoiceInfo.Name) }};\
         $s.Speak('{text}')"
    );
    std::thread::spawn(move || {
        let _ = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .creation_flags(NO_WINDOW)
            .status();
    });
}
