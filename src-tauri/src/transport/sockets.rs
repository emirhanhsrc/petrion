//! RFCOMM sessions over a blocking OS socket, shared by Windows and Linux.

use super::{emit, Event, NEXT_SESSION};
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

/// A connected socket. Dropping it closes it.
pub(super) trait Stream: Send + Sync + Sized + 'static {
    fn connect(address: &str, channel: u8) -> Result<Self, i32>;
    /// Bytes read; zero or less means the channel is gone.
    fn receive(&self, buffer: &mut [u8]) -> isize;
    fn send(&self, bytes: &[u8]) -> isize;
    /// Unblocks a pending `receive`.
    fn shutdown(&self);
}

pub(super) struct Sessions<S>(Mutex<Option<HashMap<u64, Option<Arc<S>>>>>);

impl<S: Stream> Sessions<S> {
    pub(super) const fn new() -> Self {
        Sessions(Mutex::new(None))
    }

    fn with<T>(&self, run: impl FnOnce(&mut HashMap<u64, Option<Arc<S>>>) -> T) -> T {
        run(self.0.lock().unwrap().get_or_insert_with(HashMap::new))
    }

    pub(super) fn open(&'static self, address: &str, channel: u8) -> u64 {
        let session = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
        self.with(|all| all.insert(session, None));
        let address = address.to_string();
        std::thread::spawn(move || {
            let stream = match S::connect(&address, channel) {
                Ok(stream) => Arc::new(stream),
                Err(status) => {
                    self.with(|all| all.remove(&session));
                    return emit(Event::Opened { session, status: if status == 0 { -1 } else { status } });
                }
            };
            // Closed while still connecting: dropping the socket is enough.
            let wanted = self.with(|all| all.get_mut(&session).map(|slot| *slot = Some(stream.clone())));
            if wanted.is_none() {
                return;
            }
            emit(Event::Opened { session, status: 0 });
            let mut buffer = [0u8; 1024];
            loop {
                let count = stream.receive(&mut buffer);
                if count <= 0 {
                    break;
                }
                emit(Event::Data { session, bytes: buffer[..count as usize].to_vec() });
            }
            if self.with(|all| all.remove(&session)).is_some() {
                emit(Event::Closed { session });
            }
        });
        session
    }

    pub(super) fn write(&self, session: u64, bytes: &[u8]) {
        let Some(Some(stream)) = self.with(|all| all.get(&session).cloned()) else { return };
        if stream.send(bytes) < 0 {
            stream.shutdown();
        }
    }

    pub(super) fn close(&self, session: u64) {
        if let Some(Some(stream)) = self.with(|all| all.remove(&session)) {
            stream.shutdown();
        }
    }
}
