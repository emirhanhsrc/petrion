//! IOBluetooth through the Objective-C shim in `native/rfcomm.m`.

use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::sync::atomic::Ordering;

type EventCb = extern "C" fn(u64, c_int, c_int, *const u8, usize);
type DeviceCb = extern "C" fn(*mut c_void, *const c_char, *const c_char, c_int);

extern "C" {
    fn fb_power_on() -> c_int;
    fn fb_step_brightness(delta: f32) -> c_int;
    fn fb_host_address(out: *mut c_char, size: usize);
    fn fb_paired_devices(ctx: *mut c_void, cb: DeviceCb);
    fn fb_is_connected(address: *const c_char) -> c_int;
    fn fb_connect(address: *const c_char) -> c_int;
    fn fb_disconnect(address: *const c_char) -> c_int;
    fn fb_open(address: *const c_char, fallback_channel: u8, session: u64, cb: EventCb);
    fn fb_write(session: u64, data: *const u8, len: usize);
    fn fb_close(session: u64);
}

use super::{emit, Event, PairedDevice, NEXT_SESSION};

extern "C" fn on_event(session: u64, kind: c_int, status: c_int, data: *const u8, len: usize) {
    let event = match kind {
        0 => Event::Opened { session, status },
        1 if !data.is_null() => Event::Data {
            session,
            // SAFETY: the shim passes a buffer of `len` bytes valid for this call.
            bytes: unsafe { std::slice::from_raw_parts(data, len) }.to_vec(),
        },
        2 => Event::Closed { session },
        _ => return,
    };
    emit(event);
}

extern "C" fn on_device(ctx: *mut c_void, name: *const c_char, address: *const c_char, connected: c_int) {
    // SAFETY: ctx is the Vec passed by `paired_devices`; strings are NUL-terminated.
    unsafe {
        let list = &mut *(ctx as *mut Vec<PairedDevice>);
        list.push(PairedDevice {
            name: CStr::from_ptr(name).to_string_lossy().into_owned(),
            address: CStr::from_ptr(address).to_string_lossy().into_owned(),
            connected: connected != 0,
        });
    }
}

fn c_address(address: &str) -> CString {
    CString::new(address).unwrap_or_default()
}

/// Changes the main display's brightness; returns the new percentage.
pub fn step_brightness(delta: f32) -> Option<u8> {
    u8::try_from(unsafe { fb_step_brightness(delta) }).ok()
}

pub fn power_on() -> bool {
    unsafe { fb_power_on() != 0 }
}

/// This Mac's Bluetooth address as 12 lowercase hex digits.
pub fn host_address() -> String {
    let mut buffer = [0 as c_char; 32];
    unsafe { fb_host_address(buffer.as_mut_ptr(), buffer.len()) };
    // SAFETY: the shim always NUL-terminates within the buffer.
    let text = unsafe { CStr::from_ptr(buffer.as_ptr()) }.to_string_lossy();
    text.chars().filter(char::is_ascii_hexdigit).collect::<String>().to_lowercase()
}

pub fn paired_devices() -> Vec<PairedDevice> {
    let mut list: Vec<PairedDevice> = Vec::new();
    unsafe { fb_paired_devices(&mut list as *mut _ as *mut c_void, on_device) };
    list
}

pub fn is_connected(address: &str) -> bool {
    unsafe { fb_is_connected(c_address(address).as_ptr()) != 0 }
}

/// Blocking baseband connect. Returns the IOReturn code (0 = success).
pub fn connect(address: &str) -> i32 {
    unsafe { fb_connect(c_address(address).as_ptr()) }
}

pub fn disconnect(address: &str) -> i32 {
    unsafe { fb_disconnect(c_address(address).as_ptr()) }
}

/// Starts opening a serial channel; completion arrives as `Event::Opened`.
pub fn open(address: &str, fallback_channel: u8) -> u64 {
    let session = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
    unsafe { fb_open(c_address(address).as_ptr(), fallback_channel, session, on_event) };
    session
}

pub fn write(session: u64, bytes: &[u8]) {
    unsafe { fb_write(session, bytes.as_ptr(), bytes.len()) }
}

pub fn close(session: u64) {
    unsafe { fb_close(session) }
}
