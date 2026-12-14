//! BlueZ: `bluetoothctl` for the device list, a kernel RFCOMM socket for data.

use super::sockets::{Sessions, Stream};
use super::PairedDevice;
use std::process::Command;

fn ctl(args: &[&str]) -> Option<String> {
    let output = Command::new("bluetoothctl").args(args).env("LC_ALL", "C").output().ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

fn has(text: &str, line: &str) -> bool {
    text.lines().any(|l| l.trim() == line)
}

/// "AA:BB:CC:DD:EE:FF" to bytes, most significant first.
fn parse(address: &str) -> Option<[u8; 6]> {
    let mut out = [0u8; 6];
    let mut parts = address.split(':');
    for byte in &mut out {
        *byte = u8::from_str_radix(parts.next()?, 16).ok()?;
    }
    parts.next().is_none().then_some(out)
}

pub fn power_on() -> bool {
    ctl(&["show"]).is_some_and(|t| has(&t, "Powered: yes"))
}

/// This computer's Bluetooth address as 12 lowercase hex digits.
pub fn host_address() -> String {
    let text = ctl(&["show"]).unwrap_or_default();
    let address = text.lines().find_map(|l| l.strip_prefix("Controller ")).and_then(|l| l.split(' ').next());
    address.unwrap_or_default().replace(':', "").to_lowercase()
}

pub fn paired_devices() -> Vec<PairedDevice> {
    let list = ctl(&["devices"]).unwrap_or_default();
    list.lines()
        .filter_map(|line| {
            let (address, name) = line.strip_prefix("Device ")?.split_once(' ')?;
            let info = ctl(&["info", address])?;
            has(&info, "Paired: yes").then(|| PairedDevice {
                name: name.to_string(),
                address: address.to_string(),
                connected: has(&info, "Connected: yes"),
            })
        })
        .collect()
}

pub fn is_connected(address: &str) -> bool {
    ctl(&["info", address]).is_some_and(|t| has(&t, "Connected: yes"))
}

pub fn connect(address: &str) -> i32 {
    ctl(&["connect", address]).map_or(-1, |_| 0)
}

pub fn disconnect(address: &str) -> i32 {
    ctl(&["disconnect", address]).map_or(-1, |_| 0)
}

/// Needs `brightnessctl`. The new level is not read back.
pub fn step_brightness(delta: f32) -> Option<u8> {
    let percent = (delta.abs() * 100.0).round() as u32;
    let change = format!("{percent}%{}", if delta > 0.0 { "+" } else { "-" });
    std::thread::spawn(move || {
        let _ = Command::new("brightnessctl").args(["set", &change]).status();
    });
    None
}

const AF_BLUETOOTH: i32 = 31;
const BTPROTO_RFCOMM: i32 = 3;

#[repr(C)]
struct SockaddrRc {
    family: libc::sa_family_t,
    /// Least significant byte first.
    address: [u8; 6],
    channel: u8,
}

struct Socket(i32);

impl Drop for Socket {
    fn drop(&mut self) {
        // SAFETY: the descriptor is owned by this value.
        unsafe { libc::close(self.0) };
    }
}

impl Stream for Socket {
    fn connect(address: &str, channel: u8) -> Result<Self, i32> {
        let mut bytes = parse(address).ok_or(-1)?;
        bytes.reverse();
        // SAFETY: plain socket calls with a correctly sized address structure.
        unsafe {
            let fd = libc::socket(AF_BLUETOOTH, libc::SOCK_STREAM, BTPROTO_RFCOMM);
            if fd < 0 {
                return Err(-1);
            }
            let socket = Socket(fd);
            let channel = if channel == 0 { 1 } else { channel };
            let target = SockaddrRc { family: AF_BLUETOOTH as libc::sa_family_t, address: bytes, channel };
            let size = std::mem::size_of::<SockaddrRc>() as libc::socklen_t;
            if libc::connect(fd, std::ptr::from_ref(&target).cast(), size) != 0 {
                return Err(std::io::Error::last_os_error().raw_os_error().unwrap_or(-1));
            }
            Ok(socket)
        }
    }

    fn receive(&self, buffer: &mut [u8]) -> isize {
        // SAFETY: writes at most `buffer.len()` bytes.
        unsafe { libc::recv(self.0, buffer.as_mut_ptr().cast(), buffer.len(), 0) as isize }
    }

    fn send(&self, bytes: &[u8]) -> isize {
        // SAFETY: reads exactly `bytes.len()` bytes.
        unsafe { libc::send(self.0, bytes.as_ptr().cast(), bytes.len(), libc::MSG_NOSIGNAL) as isize }
    }

    fn shutdown(&self) {
        // SAFETY: the descriptor stays open until drop.
        unsafe { libc::shutdown(self.0, libc::SHUT_RDWR) };
    }
}

static SESSIONS: Sessions<Socket> = Sessions::new();

pub fn open(address: &str, fallback_channel: u8) -> u64 {
    SESSIONS.open(address, fallback_channel)
}

pub fn write(session: u64, bytes: &[u8]) {
    SESSIONS.write(session, bytes)
}

pub fn close(session: u64) {
    SESSIONS.close(session)
}
