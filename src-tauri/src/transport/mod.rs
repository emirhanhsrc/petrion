//! Bluetooth transport: paired-device discovery and one RFCOMM byte stream.
//! Knows nothing about the Huawei protocol.

use std::sync::atomic::AtomicU64;
use std::sync::mpsc::Sender;
use std::sync::Mutex;

#[derive(Debug)]
pub enum Event {
    Opened { session: u64, status: i32 },
    Data { session: u64, bytes: Vec<u8> },
    Closed { session: u64 },
}

#[derive(Debug, Clone)]
pub struct PairedDevice {
    pub name: String,
    pub address: String,
    pub connected: bool,
}

type Sink = Box<dyn Fn(Event) + Send>;
static SINK: Mutex<Option<Sink>> = Mutex::new(None);
static NEXT_SESSION: AtomicU64 = AtomicU64::new(1);

fn emit(event: Event) {
    if let Some(sink) = SINK.lock().unwrap().as_ref() {
        sink(event);
    }
}

/// Route transport events into `sender`, wrapped by `wrap`.
pub fn set_event_sink<T: Send + 'static>(sender: Sender<T>, wrap: fn(Event) -> T) {
    *SINK.lock().unwrap() = Some(Box::new(move |event| {
        let _ = sender.send(wrap(event));
    }));
}

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;

#[cfg(any(windows, target_os = "linux"))]
mod sockets;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use self::windows::*;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;
