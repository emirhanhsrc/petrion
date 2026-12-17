//! FreeBuds 6i commands, the reducer that turns replies into state, and the
//! planner that turns a user action into a write. Command set and value tables
//! follow OpenFreebuds' `OfbDriverHuawei6I` (GPL-3.0).

use super::models::Profile;
use super::frame::{Command, Package};
use serde::{Deserialize, Serialize};

pub const BATTERY: Command = [0x01, 0x08];
pub const BATTERY_NOTIFY: Command = [0x01, 0x27];
pub const INFO: Command = [0x01, 0x07];
pub const ANC: Command = [0x2b, 0x2a];
pub const ANC_WRITE: Command = [0x2b, 0x04];
pub const ANC_NOTIFY: Command = [0x2b, 0x03];
pub const IN_EAR_NOTIFY: Command = [0x2b, 0x25];
/// Sent for every volume step swiped on an earbud.
pub const SWIPE_NOTIFY: Command = [0x2b, 0x4b];
pub const DOUBLE_TAP: Command = [0x01, 0x20];
pub const DOUBLE_TAP_WRITE: Command = [0x01, 0x1f];
pub const TRIPLE_TAP: Command = [0x01, 0x26];
pub const TRIPLE_TAP_WRITE: Command = [0x01, 0x25];
pub const LONG_PRESS: Command = [0x2b, 0x17];
pub const LONG_PRESS_WRITE: Command = [0x2b, 0x16];
pub const LONG_CYCLE: Command = [0x2b, 0x19];
pub const LONG_CYCLE_WRITE: Command = [0x2b, 0x18];
pub const SWIPE: Command = [0x2b, 0x1f];
pub const SWIPE_WRITE: Command = [0x2b, 0x1e];
pub const AUTO_PAUSE: Command = [0x2b, 0x11];
pub const AUTO_PAUSE_WRITE: Command = [0x2b, 0x10];
pub const LOW_LATENCY: Command = [0x2b, 0x6c];
pub const QUALITY: Command = [0x2b, 0xa3];
pub const QUALITY_WRITE: Command = [0x2b, 0xa2];
pub const EQ: Command = [0x2b, 0x4a];
pub const EQ_WRITE: Command = [0x2b, 0x49];
pub const LANGUAGE: Command = [0x0c, 0x02];
pub const LANGUAGE_WRITE: Command = [0x0c, 0x01];
pub const DUAL: Command = [0x2b, 0x2f];
pub const DUAL_WRITE: Command = [0x2b, 0x2e];
pub const PEERS: Command = [0x2b, 0x31];
pub const PEER_PREFERRED_WRITE: Command = [0x2b, 0x32];
pub const PEER_EXECUTE: Command = [0x2b, 0x33];
pub const PEERS_CHANGED: Command = [0x2b, 0x36];
const PEER_CONNECT: u8 = 1;
const PEER_DISCONNECT: u8 = 2;

pub const EQ_BANDS: usize = 10;
pub const EQ_LIMIT: i8 = 60;
pub const EQ_SLOTS: usize = 3;
const EQ_ENTRY: usize = 36;
const EQ_NAME_MAX: usize = EQ_ENTRY - 2 - EQ_BANDS - 1;
const EQ_FIRST_CUSTOM_ID: u8 = 100;
const STATUS_OK: [u8; 4] = [0x00, 0x01, 0x86, 0xa0];

/// Action codes we can name, per gesture. The UI offers the ones among these
/// that the earbuds also report as available.
const TAP_CODES: &[i8] = &[-1, 0, 1, 2, 7];
const CALL_CODES: &[i8] = &[-1, 0];
const PRESS_CODES: &[i8] = &[-1, 0, 10];
const CYCLE_CODES: &[i8] = &[1, 2, 3, 4];
const SWIPE_CODES: &[i8] = &[-1, 0];

/// "Symphony" is not in the firmware's list: it is selected by sending its curve
/// under a fixed id (payload captured by OpenFreebuds).
pub const SYMPHONY_ID: u8 = 0xc9;
const SYMPHONY_BANDS: [i8; EQ_BANDS] = [-5, 20, 30, 10, 0, 0, -25, -10, 10, 0];

/// The read request for a readable command.
pub fn read(cmd: Command) -> Package {
    match cmd {
        BATTERY => Package::read(cmd, [1, 2, 3]),
        INFO => Package::read(cmd, 0..32),
        EQ => Package::read(cmd, 1..=8),
        LOW_LATENCY => Package::read(cmd, [2]),
        AUTO_PAUSE | QUALITY | DUAL | PEERS => Package::read(cmd, [1]),
        _ => Package::read(cmd, [1, 2]),
    }
}

/// Everything queried after the channel opens.
pub const INITIAL_READS: [Command; 15] = [
    BATTERY, ANC, INFO, EQ, DOUBLE_TAP, TRIPLE_TAP, LONG_PRESS, LONG_CYCLE, SWIPE, AUTO_PAUSE,
    LOW_LATENCY, QUALITY, LANGUAGE, DUAL, PEERS,
];

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Cell {
    pub level: Option<u8>,
    pub charging: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Battery {
    pub left: Cell,
    pub right: Cell,
    pub case: Cell,
    /// Headsets and neckbands report one level.
    pub single: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Anc {
    /// 0 off, 1 noise cancellation, 2 awareness.
    pub mode: u8,
    /// Cancellation level, meaningful while `mode == 1`.
    pub level: u8,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Sides {
    pub left: Option<i8>,
    pub right: Option<i8>,
    pub in_call: Option<i8>,
    /// Actions that may be assigned to either earbud.
    pub options: Vec<i8>,
    pub call_options: Vec<i8>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CustomEq {
    pub id: u8,
    pub name: String,
    pub bands: Vec<i8>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Equalizer {
    pub current: u8,
    pub custom: Vec<CustomEq>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Info {
    pub firmware: Option<String>,
    pub hardware: Option<String>,
    pub model: Option<String>,
    pub submodel: Option<String>,
    pub serial: Option<String>,
    pub left_serial: Option<String>,
    pub right_serial: Option<String>,
    /// Every other field the earbuds returned, by parameter number.
    pub other: Vec<(u8, String)>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Wear {
    pub left: bool,
    pub right: bool,
}

/// A host the earbuds remember (multipoint).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Peer {
    pub address: String,
    pub name: String,
    pub connected: bool,
    pub playing: bool,
    pub preferred: bool,
    /// Filled in by the device layer.
    pub this_mac: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Dual {
    pub enabled: bool,
    pub peers: Vec<Peer>,
    /// How many records the earbuds said they would send.
    #[serde(skip)]
    pub expected: usize,
}

/// A feature stays `None` until the earbuds answer its read request, so the UI
/// only ever shows what the hardware actually reported.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct DeviceData {
    /// What this model offers; known from its name before anything is read.
    pub profile: Profile,
    pub battery: Option<Battery>,
    /// Only reported when it changes, so unknown until then.
    pub wear: Option<Wear>,
    pub dual: Option<Dual>,
    pub languages: Option<Vec<String>>,
    pub anc: Option<Anc>,
    pub eq: Option<Equalizer>,
    pub double_tap: Option<Sides>,
    pub triple_tap: Option<Sides>,
    pub long_press: Option<Sides>,
    pub long_cycle: Option<Sides>,
    pub swipe: Option<i8>,
    pub auto_pause: Option<bool>,
    pub low_latency: Option<bool>,
    pub quality_priority: Option<bool>,
    pub info: Option<Info>,
}

impl DeviceData {
    pub fn apply(&mut self, p: &Package) {
        match p.cmd {
            BATTERY | BATTERY_NOTIFY => self.apply_battery(p),
            ANC => {
                if let Some([level, mode]) = p.param(1) {
                    self.anc = Some(Anc { mode: *mode, level: *level });
                }
            }
            IN_EAR_NOTIFY => {
                if let (Some(a), Some(b)) = (p.byte(1), p.byte(2)) {
                    // The first flag is the left earbud on a FreeBuds 6i.
                    self.wear = Some(Wear { left: a == 1, right: b == 1 });
                }
            }
            DOUBLE_TAP => update_sides(&mut self.double_tap, p, TAP_CODES),
            TRIPLE_TAP => update_sides(&mut self.triple_tap, p, TAP_CODES),
            LONG_PRESS => update_sides(&mut self.long_press, p, PRESS_CODES),
            LONG_CYCLE => update_sides(&mut self.long_cycle, p, CYCLE_CODES),
            SWIPE => self.swipe = p.byte(1).map(|b| b as i8).or(self.swipe),
            AUTO_PAUSE => self.auto_pause = p.byte(1).map(|b| b == 1).or(self.auto_pause),
            LOW_LATENCY => self.low_latency = p.byte(2).map(|b| b == 1).or(self.low_latency),
            QUALITY => self.quality_priority = p.byte(2).map(|b| b == 1).or(self.quality_priority),
            EQ => self.apply_eq(p),
            DUAL => {
                if let Some(on) = p.byte(1) {
                    self.dual.get_or_insert_with(Dual::default).enabled = on == 1;
                }
            }
            PEERS => self.apply_peer(p),
            LANGUAGE => {
                let list: Vec<String> = String::from_utf8_lossy(p.param(3).unwrap_or_default())
                    .split(',')
                    .map(str::trim)
                    .filter(|l| !l.is_empty())
                    .map(String::from)
                    .collect();
                if !list.is_empty() {
                    self.languages = Some(list);
                }
            }
            INFO => self.apply_info(p),
            _ => {}
        }
    }

    fn apply_battery(&mut self, p: &Package) {
        if self.profile.single_battery {
            let Some([level]) = p.param(1) else { return };
            let single = Some(*level).filter(|l| (1..=100).contains(l));
            self.battery = Some(Battery { single, ..Battery::default() });
            return;
        }
        let Some(levels @ [_, _, _]) = p.param(2) else { return };
        let charging = p.param(3).unwrap_or_default();
        let cell = |i: usize| Cell {
            // The earbuds report 0 for a part they cannot currently see.
            level: Some(levels[i]).filter(|l| (1..=100).contains(l)),
            charging: charging.get(i) == Some(&1),
        };
        self.battery = Some(Battery { left: cell(0), right: cell(1), case: cell(2), single: None });
    }

    fn apply_eq(&mut self, p: &Package) {
        let Some(current) = p.byte(2) else { return };
        let custom = p
            .param(8)
            .unwrap_or_default()
            .chunks_exact(EQ_ENTRY)
            .filter_map(parse_custom_eq)
            .collect();
        self.eq = Some(Equalizer { current, custom });
    }

    fn apply_info(&mut self, p: &Package) {
        let text = |kind| {
            p.param(kind)
                .map(|v| String::from_utf8_lossy(v).trim_matches('\0').trim().to_string())
                .filter(|s| !s.is_empty())
        };
        // Parameter 24 is "L-<serial>,R-<serial>".
        let pair = text(24).unwrap_or_default();
        let earbud = |prefix: &str| pair.split(',').find_map(|s| s.strip_prefix(prefix)).map(String::from);
        let other = p
            .params
            .iter()
            .filter(|(kind, v)| ![3, 7, 9, 10, 15, 24, 127].contains(kind) && !v.is_empty())
            .map(|(kind, v)| {
                let printable = v.iter().all(|b| b.is_ascii_graphic() || *b == b' ');
                let value = if printable {
                    String::from_utf8_lossy(v).into_owned()
                } else {
                    v.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" ")
                };
                (*kind, value)
            })
            .collect();
        let info = Info {
            hardware: text(3),
            firmware: text(7),
            serial: text(9),
            submodel: text(10),
            model: text(15),
            left_serial: earbud("L-"),
            right_serial: earbud("R-"),
            other,
        };
        if info != Info::default() {
            self.info = Some(info);
        }
    }
}

impl DeviceData {
    fn apply_peer(&mut self, p: &Package) {
        let (Some(count), Some(_), Some(address)) = (p.byte(2), p.byte(3), p.param(4)) else { return };
        if address.len() != 6 {
            return;
        }
        let dual = self.dual.get_or_insert_with(Dual::default);
        dual.expected = count as usize;
        let state = p.byte(5).unwrap_or(0);
        let peer = Peer {
            address: address.iter().map(|b| format!("{b:02x}")).collect(),
            name: String::from_utf8_lossy(p.param(9).unwrap_or_default()).trim_matches('\0').to_string(),
            connected: state > 0,
            playing: state == 9,
            preferred: p.byte(7) == Some(1),
            this_mac: false,
        };
        // Records arrive in any order (a FreeBuds 6i counts down).
        dual.peers.retain(|other| other.address != peer.address);
        dual.peers.push(peer);
    }
}

fn update_sides(slot: &mut Option<Sides>, p: &Package, known: &[i8]) {
    let value = |kind| p.byte(kind).map(|b| b as i8);
    if value(1).is_none() && value(2).is_none() {
        return;
    }
    *slot = Some(Sides {
        left: value(1),
        right: value(2),
        in_call: value(4),
        options: named(p.param(3), known),
        call_options: named(p.param(6), CALL_CODES),
    });
}

fn named(reported: Option<&[u8]>, known: &[i8]) -> Vec<i8> {
    reported
        .unwrap_or_default()
        .iter()
        .map(|b| *b as i8)
        .filter(|code| known.contains(code))
        .collect()
}

fn parse_custom_eq(entry: &[u8]) -> Option<CustomEq> {
    let count = *entry.get(1)? as usize;
    let bands = entry.get(2..2 + count)?;
    if count == 0 {
        return None;
    }
    let label = &entry[2 + count..];
    let end = label.iter().position(|b| *b == 0).unwrap_or(label.len());
    Some(CustomEq {
        id: entry[0],
        name: String::from_utf8_lossy(&label[..end]).into_owned(),
        bands: bands.iter().map(|b| *b as i8).collect(),
    })
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gesture {
    DoubleTap,
    DoubleTapCall,
    TripleTap,
    LongPress,
    LongCycle,
    Swipe,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Toggle {
    AutoPause,
    LowLatency,
    QualityPriority,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Setting {
    AncMode { mode: u8 },
    AncLevel { level: u8 },
    Gesture { gesture: Gesture, side: Option<Side>, code: i8 },
    Toggle { key: Toggle, value: bool },
    EqSelect { id: u8 },
    EqSave { id: Option<u8>, name: String, bands: Vec<i8> },
    EqDelete { id: u8 },
    DualEnabled { value: bool },
    PeerConnect { address: String, connect: bool },
    PeerPreferred { address: String },
    Language { code: String },
}

/// A write plus the command to re-read so state reflects what the device kept.
#[derive(Debug, PartialEq)]
pub struct Plan {
    pub write: Package,
    pub verify: Command,
    /// Some writes are never acknowledged; waiting for a reply would only fail.
    pub acknowledged: bool,
}

impl Setting {
    pub fn plan(&self, data: &DeviceData) -> Result<Plan, String> {
        let unsupported = || "Bu ayar bağlı kulaklıkta yok.".to_string();
        let invalid = || "Bu değer desteklenmiyor.".to_string();
        let plan = |cmd, params, verify| Ok(Plan { write: Package::new(cmd, params), verify, acknowledged: true });
        let fire = |cmd, params, verify| Ok(Plan { write: Package::new(cmd, params), verify, acknowledged: false });
        let peer = |address: &str| {
            data.dual
                .as_ref()
                .and_then(|d| d.peers.iter().find(|p| p.address == address))
                .ok_or_else(invalid)
        };
        let bytes = |address: &str| -> Vec<u8> {
            (0..6).filter_map(|i| u8::from_str_radix(address.get(i * 2..i * 2 + 2)?, 16).ok()).collect()
        };
        match self {
            Setting::AncMode { mode } => {
                data.anc.as_ref().ok_or_else(unsupported)?;
                if *mode > 2 {
                    return Err(invalid());
                }
                let level = if *mode == 0 { 0x00 } else { 0xff };
                plan(ANC_WRITE, vec![(1, vec![*mode, level])], ANC)
            }
            Setting::AncLevel { level } => {
                let anc = data.anc.as_ref().ok_or_else(unsupported)?;
                if anc.mode != 1 || !data.profile.anc_levels.contains(level) {
                    return Err(invalid());
                }
                plan(ANC_WRITE, vec![(1, vec![1, *level])], ANC)
            }
            Setting::Gesture { gesture, side, code } => {
                let (slot, write, verify) = match gesture {
                    Gesture::DoubleTap | Gesture::DoubleTapCall => (&data.double_tap, DOUBLE_TAP_WRITE, DOUBLE_TAP),
                    Gesture::TripleTap => (&data.triple_tap, TRIPLE_TAP_WRITE, TRIPLE_TAP),
                    Gesture::LongPress => (&data.long_press, LONG_PRESS_WRITE, LONG_PRESS),
                    Gesture::LongCycle => (&data.long_cycle, LONG_CYCLE_WRITE, LONG_CYCLE),
                    Gesture::Swipe => {
                        data.swipe.ok_or_else(unsupported)?;
                        if !SWIPE_CODES.contains(code) {
                            return Err(invalid());
                        }
                        let v = vec![*code as u8];
                        return plan(SWIPE_WRITE, vec![(1, v.clone()), (2, v)], SWIPE);
                    }
                };
                let slot = slot.as_ref().ok_or_else(unsupported)?;
                let (kind, allowed) = match (gesture, side) {
                    (Gesture::DoubleTapCall, _) => (4, &slot.call_options),
                    (_, Some(Side::Left)) => (1, &slot.options),
                    (_, Some(Side::Right)) => (2, &slot.options),
                    (_, None) => return Err(invalid()),
                };
                if !allowed.contains(code) {
                    return Err(invalid());
                }
                plan(write, vec![(kind, vec![*code as u8])], verify)
            }
            Setting::Toggle { key, value } => {
                let (current, write, verify) = match key {
                    Toggle::AutoPause => (data.auto_pause, AUTO_PAUSE_WRITE, AUTO_PAUSE),
                    Toggle::LowLatency => (data.low_latency, LOW_LATENCY, LOW_LATENCY),
                    Toggle::QualityPriority => (data.quality_priority, QUALITY_WRITE, QUALITY),
                };
                current.ok_or_else(unsupported)?;
                plan(write, vec![(1, vec![*value as u8])], verify)
            }
            Setting::EqSelect { id } => {
                let eq = data.eq.as_ref().ok_or_else(unsupported)?;
                if let Some(custom) = eq.custom.iter().find(|c| c.id == *id) {
                    plan(EQ_WRITE, eq_payload(custom.id, &custom.name, &custom.bands, 1), EQ)
                } else if !data.profile.eq_presets.iter().any(|(known, _)| known == id) {
                    Err(invalid())
                } else if *id == SYMPHONY_ID {
                    plan(EQ_WRITE, eq_payload(*id, "201", &SYMPHONY_BANDS, 1), EQ)
                } else {
                    plan(EQ_WRITE, vec![(1, vec![*id])], EQ)
                }
            }
            Setting::EqSave { id, name, bands } => {
                if !data.profile.custom_eq {
                    return Err(unsupported());
                }
                let eq = data.eq.as_ref().ok_or_else(unsupported)?;
                let in_range = bands.iter().all(|b| (-EQ_LIMIT..=EQ_LIMIT).contains(b));
                if bands.len() != EQ_BANDS || !in_range {
                    return Err(invalid());
                }
                let name = truncate(name.trim(), EQ_NAME_MAX);
                if name.is_empty() {
                    return Err("Ön ayara bir ad ver.".into());
                }
                let id = match id {
                    Some(id) if eq.custom.iter().any(|c| c.id == *id) => *id,
                    Some(_) => return Err(invalid()),
                    None if eq.custom.len() >= EQ_SLOTS => {
                        return Err("Kulaklık en fazla üç özel ön ayar tutuyor. Önce birini sil.".into())
                    }
                    None => (EQ_FIRST_CUSTOM_ID..)
                        .find(|i| eq.custom.iter().all(|c| c.id != *i))
                        .ok_or_else(invalid)?,
                };
                plan(EQ_WRITE, eq_payload(id, name, bands, 1), EQ)
            }
            Setting::DualEnabled { value } => {
                data.dual.as_ref().ok_or_else(unsupported)?;
                plan(DUAL_WRITE, vec![(1, vec![*value as u8])], DUAL)
            }
            Setting::PeerConnect { address, connect } => {
                // Dropping this Mac would cut the channel carrying the command.
                if peer(address)?.this_mac && !connect {
                    return Err("Bu Mac'in bağlantısını ana sayfadan kesebilirsin.".into());
                }
                let command = if *connect { PEER_CONNECT } else { PEER_DISCONNECT };
                fire(PEER_EXECUTE, vec![(command, bytes(address))], PEERS)
            }
            Setting::PeerPreferred { address } => {
                peer(address)?;
                fire(PEER_PREFERRED_WRITE, vec![(1, bytes(address))], PEERS)
            }
            Setting::Language { code } => {
                let known = data.languages.as_ref().ok_or_else(unsupported)?;
                if !known.contains(code) {
                    return Err(invalid());
                }
                plan(LANGUAGE_WRITE, vec![(1, code.as_bytes().to_vec()), (2, vec![1])], LANGUAGE)
            }
            Setting::EqDelete { id } => {
                let eq = data.eq.as_ref().ok_or_else(unsupported)?;
                let custom = eq.custom.iter().find(|c| c.id == *id).ok_or_else(invalid)?;
                plan(EQ_WRITE, eq_payload(custom.id, &custom.name, &custom.bands, 2), EQ)
            }
        }
    }
}

/// `Some(true)` for a swipe up. Parameter 2 is `[direction, old level, new level]`;
/// which earbud was swiped is not reported.
pub fn swipe_up(p: &Package) -> Option<bool> {
    match (p.cmd, p.param(2)) {
        (SWIPE_NOTIFY, Some([direction @ (0 | 1), _, _])) => Some(*direction == 0),
        _ => None,
    }
}

/// How many of the earbuds' own volume levels (0 to 15) a swipe moved.
pub fn swipe_delta(p: &Package) -> Option<i32> {
    match (p.cmd, p.param(2)) {
        (SWIPE_NOTIFY, Some([0 | 1, before, after])) => Some(i32::from(*after) - i32::from(*before)),
        _ => None,
    }
}

/// Error reported in a write acknowledgement, if any.
pub fn rejection(reply: &Package) -> Option<String> {
    reply
        .param(127)
        .filter(|status| *status != STATUS_OK)
        .map(|_| "Kulaklık değişikliği reddetti.".to_string())
}

fn eq_payload(id: u8, name: &str, bands: &[i8], action: u8) -> Vec<(u8, Vec<u8>)> {
    vec![
        (1, vec![id]),
        (2, vec![bands.len() as u8]),
        (3, bands.iter().map(|b| *b as u8).collect()),
        (4, name.as_bytes().to_vec()),
        (5, vec![action]),
    ]
}

fn truncate(s: &str, max: usize) -> &str {
    let mut end = s.len().min(max);
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply(cmd: Command, params: &[(u8, &[u8])]) -> Package {
        Package::new(cmd, params.iter().map(|(t, v)| (*t, v.to_vec())).collect())
    }

    #[test]
    fn battery_hides_unreported_parts() {
        let mut data = DeviceData::default();
        data.apply(&reply(BATTERY, &[(1, &[70]), (2, &[80, 90, 0]), (3, &[0, 1, 0])]));
        let battery = data.battery.unwrap();
        assert_eq!(battery.left, Cell { level: Some(80), charging: false });
        assert_eq!(battery.right, Cell { level: Some(90), charging: true });
        assert_eq!(battery.case.level, None);
    }

    #[test]
    fn unsupported_features_cannot_be_written() {
        let data = DeviceData::default();
        assert!(Setting::AncMode { mode: 1 }.plan(&data).is_err());
        assert!(Setting::Toggle { key: Toggle::LowLatency, value: true }.plan(&data).is_err());
    }

    #[test]
    fn anc_mode_and_level_payloads() {
        let mut data = DeviceData::default();
        data.apply(&reply(ANC, &[(1, &[3, 1])]));
        assert_eq!(data.anc, Some(Anc { mode: 1, level: 3 }));
        let off = Setting::AncMode { mode: 0 }.plan(&data).unwrap();
        assert_eq!(off.write.param(1), Some(&[0u8, 0][..]));
        let level = Setting::AncLevel { level: 2 }.plan(&data).unwrap();
        assert_eq!(level.write.param(1), Some(&[1u8, 2][..]));
    }

    #[test]
    fn custom_eq_round_trip_and_slot_limit() {
        let mut entry = vec![100u8, 10];
        entry.extend([10i8, -20, 0, 0, 0, 0, 0, 0, 30, -60].map(|b| b as u8));
        entry.extend_from_slice(b"Night");
        entry.resize(36, 0);
        let mut data = DeviceData::default();
        data.apply(&reply(EQ, &[(2, &[100]), (8, &entry)]));
        let custom = &data.eq.as_ref().unwrap().custom[0];
        assert_eq!((custom.name.as_str(), custom.bands[1], custom.bands[9]), ("Night", -20, -60));

        let save = Setting::EqSave { id: None, name: "New".into(), bands: vec![0; 10] };
        assert_eq!(save.plan(&data).unwrap().write.byte(1), Some(101));
        let loud = Setting::EqSave { id: None, name: "x".into(), bands: vec![61; 10] };
        assert!(loud.plan(&data).is_err());

        let one = data.eq.as_ref().unwrap().custom[0].clone();
        data.eq.as_mut().unwrap().custom = vec![one.clone(), one.clone(), one];
        assert!(save.plan(&data).is_err());
    }

    #[test]
    fn gestures_follow_what_the_earbuds_offer() {
        // Captured from a FreeBuds 6i: triple tap offers no "play/pause".
        let mut data = DeviceData::default();
        data.apply(&reply(TRIPLE_TAP, &[(1, &[2]), (2, &[2]), (3, &[2, 4, 5, 6, 7, 0xff])]));
        assert_eq!(data.triple_tap.as_ref().unwrap().options, vec![2, 7, -1]);
        let set = |code| Setting::Gesture { gesture: Gesture::TripleTap, side: Some(Side::Left), code };
        assert!(set(1).plan(&data).is_err());
        assert_eq!(set(7).plan(&data).unwrap().write.param(1), Some(&[7u8][..]));
    }

    #[test]
    fn peers_accumulate_and_this_mac_cannot_be_dropped() {
        let mut data = DeviceData::default();
        for (index, name) in [(1u8, "Phone"), (0, "Mac")] {
            data.apply(&reply(PEERS, &[(2, &[2]), (3, &[index]), (4, &[1, 2, 3, 4, 5, index]), (5, &[9]), (9, name.as_bytes())]));
        }
        let dual = data.dual.as_mut().unwrap();
        assert_eq!((dual.peers.len(), dual.expected), (2, 2));
        dual.peers[1].this_mac = true;
        let drop = |i: u8| Setting::PeerConnect { address: format!("0102030405{i:02x}"), connect: false };
        assert!(drop(0).plan(&data).is_err());
        let plan = drop(1).plan(&data).unwrap();
        assert_eq!(plan.write.param(2), Some(&[1u8, 2, 3, 4, 5, 1][..]));
        assert!(!plan.acknowledged);
    }

    #[test]
    fn per_earbud_serials_are_split() {
        let mut data = DeviceData::default();
        data.apply(&reply(INFO, &[(24, b"L-AAA111,R-BBB222"), (25, &[2])]));
        let info = data.info.unwrap();
        assert_eq!((info.left_serial.as_deref(), info.right_serial.as_deref()), (Some("AAA111"), Some("BBB222")));
        assert_eq!(info.other, vec![(25, "02".to_string())]);
    }

    #[test]
    fn swipes_captured_from_the_earbuds() {
        let swipe = |v: [u8; 3]| swipe_up(&reply(SWIPE_NOTIFY, &[(1, &[0]), (2, &v)]));
        assert_eq!(swipe([1, 15, 14]), Some(false));
        assert_eq!(swipe([0, 13, 14]), Some(true));
        assert_eq!(swipe_up(&reply(BATTERY, &[(2, &[0, 1, 2])])), None);
        let delta = |v: [u8; 3]| swipe_delta(&reply(SWIPE_NOTIFY, &[(1, &[0]), (2, &v)]));
        assert_eq!(delta([1, 15, 14]), Some(-1));
        assert_eq!(delta([0, 13, 14]), Some(1));
        assert_eq!(delta([0, 15, 15]), Some(0));
    }

    #[test]
    fn device_status_codes() {
        assert_eq!(rejection(&reply(AUTO_PAUSE_WRITE, &[(127, &STATUS_OK)])), None);
        assert!(rejection(&reply(AUTO_PAUSE_WRITE, &[(127, &[0, 0, 0, 1])])).is_some());
    }
}
