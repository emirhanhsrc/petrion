//! What differs between operating systems outside Bluetooth: the media player,
//! output volume, spoken prompts and user shortcuts.

#[cfg(target_os = "macos")]
mod actions;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;

#[cfg(any(windows, target_os = "linux"))]
mod folder;
#[cfg(any(windows, test))]
mod actions_windows;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use self::windows::*;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;
