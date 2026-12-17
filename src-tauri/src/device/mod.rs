//! Connection state machine. One thread owns the serial channel; the UI talks to
//! it through `Handle` and receives a `Snapshot` after every change.

use crate::protocol::features::{self, DeviceData, Setting};
use crate::protocol::frame::{Command, Decoder, Package};
use crate::protocol::models::{self, Model};
use crate::transport::{self, Event, PairedDevice};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const TICK: Duration = Duration::from_secs(2);
const REPLY_TIMEOUT: Duration = Duration::from_secs(2);
const OPEN_TIMEOUT: Duration = Duration::from_secs(12);
const POLL_EVERY: Duration = Duration::from_secs(30);
const MAX_BACKOFF: Duration = Duration::from_secs(30);
/// How long a mode change waits to be explained by an earbud going in or out.
const TOUCH_SETTLE: Duration = Duration::from_millis(1500);
/// Mode reports this soon after our own write are its echo.
const ECHO: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Link {
    #[default]
    Searching,
    BluetoothOff,
    NotPaired,
    Disconnected,
    Connecting,
    Connected,
    /// Audio is connected but the control channel could not be opened.
    Unreachable,
}

/// Noise mode changes made on the earbuds themselves (touch and hold).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Touch {
    pub count: u32,
    pub previous_mode: u8,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Snapshot {
    pub touch: Touch,
    /// Volume steps swiped on the earbuds since start.
    pub swipes_up: u32,
    pub swipes_down: u32,
    /// Net change of the earbuds' own volume level from those swipes.
    pub swipe_volume: i32,
    pub link: Link,
    pub name: Option<String>,
    pub address: Option<String>,
    /// Unix milliseconds of the last reply from the earbuds.
    pub last_sync: Option<u64>,
    pub data: DeviceData,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Action {
    Connect,
    Disconnect,
    Refresh,
    Set { setting: Setting },
}

type Reply = Sender<Result<(), String>>;

enum Msg {
    Transport(Event),
    Request(Action, Reply),
}

#[derive(Clone)]
pub struct Handle {
    tx: Sender<Msg>,
    snapshot: Arc<Mutex<Snapshot>>,
}

impl Handle {
    pub fn snapshot(&self) -> Snapshot {
        self.snapshot.lock().unwrap().clone()
    }

    /// Blocks until the earbuds acknowledge; do not call on the main thread,
    /// which must stay free to deliver Bluetooth callbacks.
    pub fn perform(&self, action: Action) -> Result<(), String> {
        let (tx, rx) = mpsc::channel();
        let gone = || "Bluetooth hizmeti durdu.".to_string();
        self.tx.send(Msg::Request(action, tx)).map_err(|_| gone())?;
        rx.recv().map_err(|_| gone())?
    }
}

pub fn spawn(on_change: impl Fn(&Snapshot) + Send + 'static) -> Handle {
    let (tx, rx) = mpsc::channel();
    transport::set_event_sink(tx.clone(), Msg::Transport);
    let shared = Arc::new(Mutex::new(Snapshot::default()));
    let handle = Handle { tx, snapshot: shared.clone() };
    std::thread::Builder::new()
        .name("perion-device".into())
        .spawn(move || {
            Worker {
                rx,
                shared,
                on_change: Box::new(on_change),
                state: Snapshot::default(),
                session: None,
                decoder: Decoder::default(),
                queued: VecDeque::new(),
                auto_connect: true,
                retry_at: Instant::now(),
                backoff: TICK,
                polled: Instant::now(),
                asking: None,
                touched: None,
                wear_changed: None,
                wrote_anc: None,
            }
            .run()
        })
        .expect("spawn device thread");
    handle
}

struct Worker {
    rx: Receiver<Msg>,
    shared: Arc<Mutex<Snapshot>>,
    on_change: Box<dyn Fn(&Snapshot) + Send>,
    state: Snapshot,
    session: Option<u64>,
    decoder: Decoder,
    queued: VecDeque<(Action, Reply)>,
    /// Cleared when the user disconnects, so we do not undo their choice.
    auto_connect: bool,
    retry_at: Instant,
    backoff: Duration,
    polled: Instant,
    /// Command whose reply we are waiting for.
    asking: Option<Command>,
    /// A mode change not yet confirmed as a touch, with the mode before it.
    touched: Option<(Instant, u8)>,
    wear_changed: Option<Instant>,
    wrote_anc: Option<Instant>,
}

impl Worker {
    fn run(mut self) {
        let mut next_tick = Instant::now();
        loop {
            while let Some((action, reply)) = self.queued.pop_front() {
                let result = self.handle(action);
                let _ = reply.send(result);
            }
            if Instant::now() >= next_tick {
                self.tick();
                next_tick = Instant::now() + TICK;
                continue;
            }
            self.settle_touch();
            let wake = self.touched.map_or(next_tick, |(at, _)| next_tick.min(at + TOUCH_SETTLE));
            match self.rx.recv_timeout(wake.saturating_duration_since(Instant::now())) {
                Ok(Msg::Request(action, reply)) => self.queued.push_back((action, reply)),
                Ok(Msg::Transport(event)) => self.on_event(event),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    fn publish(&mut self) {
        let mut shared = self.shared.lock().unwrap();
        if *shared == self.state {
            return;
        }
        *shared = self.state.clone();
        drop(shared);
        (self.on_change)(&self.state);
    }

    fn find_device() -> Option<PairedDevice> {
        let mut matches: Vec<_> = transport::paired_devices()
            .into_iter()
            .filter(|d| models::find(&d.name).is_some())
            .collect();
        matches.sort_by_key(|d| !d.connected);
        matches.into_iter().next()
    }

    fn model(&self) -> Option<&'static Model> {
        models::find(self.state.name.as_deref()?)
    }

    /// Everything this model can be asked about.
    fn reads(&self) -> &'static [Command] {
        self.model().map_or(&features::INITIAL_READS, |m| m.reads)
    }

    /// Drop the control channel and forget everything read through it.
    fn reset(&mut self, link: Link) {
        if let Some(session) = self.session.take() {
            transport::close(session);
        }
        self.decoder = Decoder::default();
        self.state.data = DeviceData::default();
        if let Some(model) = self.model() {
            self.state.data.profile = model.profile;
        }
        self.state.last_sync = None;
        self.state.link = link;
        self.publish();
    }

    fn tick(&mut self) {
        if !transport::power_on() {
            return self.reset(Link::BluetoothOff);
        }
        let Some(device) = Self::find_device() else {
            self.state.name = None;
            self.state.address = None;
            return self.reset(Link::NotPaired);
        };
        self.state.name = Some(device.name);
        self.state.address = Some(device.address);
        if !device.connected {
            self.backoff = TICK;
            self.retry_at = Instant::now();
            return self.reset(Link::Disconnected);
        }
        if self.session.is_none() {
            if !self.auto_connect {
                return self.reset(Link::Disconnected);
            }
            if Instant::now() >= self.retry_at {
                let _ = self.open_session();
            }
        } else if self.polled.elapsed() >= POLL_EVERY {
            self.polled = Instant::now();
            let polled: Vec<Command> =
                self.reads().iter().copied().filter(|c| [features::BATTERY, features::ANC].contains(c)).collect();
            self.refresh(&polled);
        }
        self.publish();
    }

    fn open_session(&mut self) -> Result<(), String> {
        let address = self.state.address.clone().ok_or("Eşleştirilmiş kulaklık yok.")?;
        self.reset(Link::Connecting);
        let session = transport::open(&address, self.model().map_or(0, |m| m.channel));
        self.session = Some(session);
        let deadline = Instant::now() + OPEN_TIMEOUT;
        let opened = loop {
            match self.rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                Ok(Msg::Transport(Event::Opened { session: s, status })) if s == session => break status == 0,
                Ok(Msg::Transport(event)) => self.on_event(event),
                Ok(Msg::Request(action, reply)) => self.queued.push_back((action, reply)),
                Err(_) => break false,
            }
            if self.session != Some(session) {
                break false;
            }
        };
        if opened {
            self.state.link = Link::Connected;
            self.publish();
            for &cmd in self.reads() {
                if self.session != Some(session) {
                    break;
                }
                self.read(cmd);
                self.publish();
            }
            self.polled = Instant::now();
        }
        // A channel that opens but never answers is as good as closed.
        if opened && self.state.last_sync.is_some() {
            self.backoff = TICK;
            return Ok(());
        }
        self.retry_at = Instant::now() + self.backoff;
        self.backoff = (self.backoff * 2).min(MAX_BACKOFF);
        self.reset(Link::Unreachable);
        Err("Kulaklık yanıt vermedi. Otomatik olarak tekrar denenecek.".into())
    }

    fn on_event(&mut self, event: Event) {
        match event {
            Event::Data { session, bytes } if Some(session) == self.session => {
                for package in self.decoder.feed(&bytes) {
                    self.receive(&package);
                    // Changed from the earbuds themselves: ask for the new mode.
                    if package.cmd == features::ANC_NOTIFY {
                        self.send(&features::read(features::ANC));
                    }
                    if package.cmd == features::PEERS_CHANGED {
                        // Records are merged in place, so the list does not flicker.
                        self.send(&features::read(features::PEERS));
                    }
                }
                self.publish();
            }
            Event::Closed { session } if Some(session) == self.session => {
                self.session = None;
                self.retry_at = Instant::now() + TICK;
                self.reset(Link::Disconnected);
            }
            _ => {}
        }
    }

    fn settle_touch(&mut self) {
        let Some((at, previous_mode)) = self.touched else { return };
        if at.elapsed() < TOUCH_SETTLE {
            return;
        }
        self.touched = None;
        // Firmware changes the mode by itself when an earbud leaves the ear.
        if self.wear_changed.is_some_and(|w| w.elapsed() < ECHO) {
            return;
        }
        self.state.touch = Touch { count: self.state.touch.count + 1, previous_mode };
        self.publish();
    }

    fn receive(&mut self, package: &Package) {
        let mode = self.state.data.anc.as_ref().map(|a| a.mode);
        let wear = self.state.data.wear.clone();
        self.state.data.apply(package);
        if self.state.data.wear != wear {
            self.wear_changed = Some(Instant::now());
        }
        match features::swipe_up(package) {
            Some(true) => self.state.swipes_up += 1,
            Some(false) => self.state.swipes_down += 1,
            None => {}
        }
        self.state.swipe_volume += features::swipe_delta(package).unwrap_or(0);
        let ours = self.asking == Some(features::ANC) || self.wrote_anc.is_some_and(|w| w.elapsed() < ECHO);
        if let (Some(before), Some(anc)) = (mode, &self.state.data.anc) {
            if package.cmd == features::ANC && anc.mode != before && !ours {
                self.touched = Some((Instant::now(), before));
            }
        }
        if package.cmd == features::PEERS {
            let host = transport::host_address();
            for peer in self.state.data.dual.iter_mut().flat_map(|d| &mut d.peers) {
                peer.this_mac = peer.address == host;
            }
        }
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        self.state.last_sync = Some(now.as_millis() as u64);
    }

    fn send(&self, package: &Package) {
        if let Some(session) = self.session {
            transport::write(session, &package.encode());
        }
    }

    /// Send and wait for the reply with the same command id.
    fn request(&mut self, package: &Package) -> Result<Package, String> {
        let result = self.exchange(package);
        self.asking = None;
        result
    }

    fn exchange(&mut self, package: &Package) -> Result<Package, String> {
        let session = self.session.ok_or("Kulaklık bağlı değil.")?;
        self.asking = Some(package.cmd);
        self.send(package);
        let deadline = Instant::now() + REPLY_TIMEOUT;
        loop {
            match self.rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                Ok(Msg::Request(action, reply)) => self.queued.push_back((action, reply)),
                Ok(Msg::Transport(Event::Data { session: s, bytes })) if s == session => {
                    let mut answer = None;
                    for received in self.decoder.feed(&bytes) {
                        self.receive(&received);
                        if received.cmd == package.cmd {
                            answer = Some(received);
                        }
                    }
                    if let Some(answer) = answer {
                        return Ok(answer);
                    }
                }
                Ok(Msg::Transport(event)) => {
                    self.on_event(event);
                    if self.session != Some(session) {
                        return Err("Bağlantı kapandı.".into());
                    }
                }
                Err(_) => return Err("Kulaklık yanıt vermedi.".into()),
            }
        }
    }

    /// A new listing replaces the old one, so forgotten hosts disappear.
    fn forget_peers(&mut self) {
        if let Some(dual) = &mut self.state.data.dual {
            dual.peers.clear();
        }
    }

    fn read(&mut self, cmd: Command) {
        if cmd == features::PEERS {
            self.forget_peers();
        }
        if self.request(&features::read(cmd)).is_ok() && cmd == features::PEERS {
            self.collect_peers();
        }
    }

    /// The host list arrives as one frame per host.
    fn collect_peers(&mut self) {
        let deadline = Instant::now() + Duration::from_millis(1500);
        while self.state.data.dual.as_ref().is_some_and(|d| d.peers.len() < d.expected) {
            match self.rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                Ok(Msg::Request(action, reply)) => self.queued.push_back((action, reply)),
                Ok(Msg::Transport(event)) => self.on_event(event),
                Err(_) => break,
            }
        }
    }

    fn refresh(&mut self, commands: &[Command]) {
        for cmd in commands {
            self.read(*cmd);
        }
        self.publish();
    }

    fn handle(&mut self, action: Action) -> Result<(), String> {
        match action {
            Action::Connect => {
                let address = self.state.address.clone().ok_or("Önce kulaklığı Sistem Ayarları'ndan eşleştir.")?;
                self.auto_connect = true;
                if !transport::is_connected(&address) {
                    self.state.link = Link::Connecting;
                    self.publish();
                    if transport::connect(&address) != 0 {
                        self.reset(Link::Disconnected);
                        return Err("Bağlanılamadı. Kutuyu bilgisayarın yanında açıp tekrar dene.".into());
                    }
                }
                self.open_session()
            }
            Action::Disconnect => {
                self.auto_connect = false;
                let address = self.state.address.clone();
                self.reset(Link::Disconnected);
                match address.map(|a| transport::disconnect(&a)) {
                    Some(0) | None => Ok(()),
                    Some(_) => Err("Kulaklığın bağlantısı kesilemedi.".into()),
                }
            }
            Action::Refresh => {
                if self.session.is_none() {
                    self.retry_at = Instant::now();
                    self.tick();
                } else {
                    self.refresh(self.reads());
                }
                Ok(())
            }
            Action::Set { setting } => {
                let plan = setting.plan(&self.state.data)?;
                if plan.verify == features::ANC {
                    self.wrote_anc = Some(Instant::now());
                }
                let reply = if plan.acknowledged {
                    self.request(&plan.write).map(Some)
                } else {
                    self.send(&plan.write);
                    std::thread::sleep(Duration::from_millis(1200));
                    Ok(None)
                };
                // Re-read even after a failure so the UI shows the true value.
                if plan.verify == features::LOW_LATENCY {
                    std::thread::sleep(Duration::from_millis(600));
                }
                self.refresh(&[plan.verify]);
                match reply {
                    Ok(reply) => reply.as_ref().and_then(features::rejection).map_or(Ok(()), Err),
                    Err(error) => Err(error),
                }
            }
        }
    }
}
