//! Huawei and Honor models that speak this protocol, and what each one offers.
//! Only the FreeBuds 6i has been run on hardware; the rest follow OpenFreebuds.

use super::features::*;
use super::frame::Command;
use serde::Serialize;

/// What the interface and the write checks need to know about a model.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Profile {
    pub tested: bool,
    /// Noise cancellation strengths; empty when there is only on and off.
    pub anc_levels: &'static [u8],
    /// Firmware presets as `(id, kind)`; the same id differs between models.
    pub eq_presets: &'static [(u8, &'static str)],
    pub custom_eq: bool,
    /// One battery, not a pair of earbuds in a case.
    pub single_battery: bool,
}

#[derive(Debug)]
pub struct Model {
    /// Bluetooth name without the maker.
    pub name: &'static str,
    /// RFCOMM channel. 0 asks the operating system for the serial port service.
    pub channel: u8,
    /// Read after connecting. A command a model ignores costs a timeout.
    pub reads: &'static [Command],
    pub profile: Profile,
}

const FOUR_LEVELS: &[u8] = &[1, 0, 2, 3];
const THREE_LEVELS: &[u8] = &[1, 0, 2];
const CLASSIC: &[(u8, &str)] = &[(1, "default"), (2, "bass"), (3, "treble"), (9, "voices")];
const WITH_SYMPHONY: &[(u8, &str)] =
    &[(1, "default"), (2, "bass"), (3, "treble"), (9, "voices"), (SYMPHONY_ID, "symphony")];
const PRO_SERIES: &[(u8, &str)] = &[(5, "default"), (1, "bass"), (2, "treble"), (9, "voices")];
const SEVEN: &[(u8, &str)] =
    &[(5, "default"), (9, "voices"), (2, "bass"), (13, "movie"), (15, "podcast"), (14, "game"), (16, "sport")];

const BASE: Profile =
    Profile { tested: false, anc_levels: &[], eq_presets: &[], custom_eq: false, single_battery: false };

impl Default for Profile {
    fn default() -> Self {
        FREEBUDS_6I.profile
    }
}

const FREEBUDS_6I: Model = Model {
    name: "FreeBuds 6i",
    channel: 0,
    reads: &INITIAL_READS,
    profile: Profile { tested: true, anc_levels: FOUR_LEVELS, eq_presets: WITH_SYMPHONY, custom_eq: true, ..BASE },
};

/// Everything but the low latency switch and dual connection.
const EARLY: &[Command] = &[BATTERY, ANC, INFO, DOUBLE_TAP, LONG_PRESS, LONG_CYCLE, AUTO_PAUSE, LANGUAGE];
const FULL: &[Command] = &INITIAL_READS;
const PRO3_READS: &[Command] = &[
    BATTERY, ANC, INFO, EQ, DOUBLE_TAP, LONG_PRESS, LONG_CYCLE, SWIPE, AUTO_PAUSE, LOW_LATENCY, QUALITY,
    LANGUAGE, DUAL, PEERS,
];

const fn model(name: &'static str, channel: u8, reads: &'static [Command], profile: Profile) -> Model {
    Model { name, channel, reads, profile }
}

const fn levels(anc_levels: &'static [u8]) -> Profile {
    Profile { anc_levels, ..BASE }
}

const EARBUDS_4I: Profile = BASE;

pub static MODELS: [Model; 22] = [
    FREEBUDS_6I,
    // Its tap codes mean different things, so gestures are left alone.
    model("FreeBuds 3", 1, &[BATTERY, INFO, LANGUAGE], BASE),
    model("FreeBuds 4i", 16, EARLY, EARBUDS_4I),
    model("FreeBuds 5i", 16, FULL, Profile { anc_levels: FOUR_LEVELS, eq_presets: CLASSIC, ..BASE }),
    model("FreeBuds 7", 1, FULL, Profile { anc_levels: FOUR_LEVELS, eq_presets: SEVEN, custom_eq: true, ..BASE }),
    model("FreeBuds Pro", 1, &[BATTERY, ANC, INFO, LONG_PRESS, LONG_CYCLE, SWIPE, LANGUAGE, DUAL, PEERS], levels(FOUR_LEVELS)),
    model(
        "FreeBuds Pro 2", 1,
        &[BATTERY, ANC, INFO, EQ, LONG_PRESS, LONG_CYCLE, SWIPE, AUTO_PAUSE, QUALITY, LANGUAGE, DUAL, PEERS],
        Profile { anc_levels: THREE_LEVELS, eq_presets: &[(1, "default"), (2, "bass"), (3, "treble")], ..BASE },
    ),
    model("FreeBuds Pro 3", 1, PRO3_READS, Profile { anc_levels: FOUR_LEVELS, eq_presets: PRO_SERIES, custom_eq: true, ..BASE }),
    model("FreeBuds Pro 4", 1, PRO3_READS, Profile { anc_levels: FOUR_LEVELS, eq_presets: PRO_SERIES, custom_eq: true, ..BASE }),
    model("FreeBuds Pro 5", 1, PRO3_READS, Profile { anc_levels: FOUR_LEVELS, eq_presets: PRO_SERIES, custom_eq: true, ..BASE }),
    model("FreeBuds SE", 16, &[BATTERY, INFO, DOUBLE_TAP], BASE),
    model(
        "FreeBuds SE 2", 1, &[BATTERY, INFO, EQ, DOUBLE_TAP, TRIPLE_TAP, LOW_LATENCY],
        Profile { eq_presets: CLASSIC, ..BASE },
    ),
    model(
        "FreeBuds SE 4 ANC", 1,
        &[BATTERY, ANC, INFO, EQ, DOUBLE_TAP, TRIPLE_TAP, LONG_PRESS, LONG_CYCLE, LOW_LATENCY],
        Profile { anc_levels: FOUR_LEVELS, eq_presets: CLASSIC, ..BASE },
    ),
    model(
        "FreeBuds Studio", 1, &[BATTERY, ANC, INFO, AUTO_PAUSE],
        Profile { anc_levels: FOUR_LEVELS, single_battery: true, ..BASE },
    ),
    // Open ear: no noise control.
    model(
        "FreeClip", 16,
        &[BATTERY, INFO, EQ, DOUBLE_TAP, LONG_PRESS, SWIPE, AUTO_PAUSE, LOW_LATENCY, QUALITY, LANGUAGE, DUAL, PEERS],
        Profile { eq_presets: PRO_SERIES, ..BASE },
    ),
    model(
        "FreeClip 2", 1,
        &[BATTERY, INFO, EQ, DOUBLE_TAP, TRIPLE_TAP, LONG_PRESS, LONG_CYCLE, SWIPE, AUTO_PAUSE, LOW_LATENCY, QUALITY, LANGUAGE, DUAL, PEERS],
        Profile { eq_presets: CLASSIC, ..BASE },
    ),
    model("FreeLace Pro", 16, &[BATTERY, ANC, INFO, LANGUAGE], Profile { anc_levels: THREE_LEVELS, single_battery: true, ..BASE }),
    model(
        "FreeLace Pro 2", 1,
        &[BATTERY, ANC, INFO, EQ, LONG_PRESS, LONG_CYCLE, LOW_LATENCY, QUALITY, LANGUAGE, DUAL, PEERS],
        Profile { anc_levels: FOUR_LEVELS, custom_eq: true, single_battery: true, ..BASE },
    ),
    model("HONOR Earbuds 2", 16, EARLY, EARBUDS_4I),
    model("HONOR Earbuds 2 SE", 16, EARLY, EARBUDS_4I),
    model("HONOR Earbuds 2 Lite", 16, EARLY, EARBUDS_4I),
    model("Earbuds S2", 1, &[BATTERY, ANC, INFO, LANGUAGE], levels(THREE_LEVELS)),
];

/// The model a Bluetooth name belongs to. The longest match wins, and a name
/// that goes on with another number ("Pro 6") is a model we do not know.
pub fn find(device_name: &str) -> Option<&'static Model> {
    MODELS
        .iter()
        .filter(|m| {
            device_name.find(m.name).is_some_and(|at| {
                let rest = device_name[at + m.name.len()..].trim_start();
                !rest.starts_with(|c: char| c.is_alphanumeric())
            })
        })
        .max_by_key(|m| m.name.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_resolve_to_the_exact_model() {
        let name = |n: &str| find(n).map(|m| m.name);
        assert_eq!(name("HUAWEI FreeBuds 6i"), Some("FreeBuds 6i"));
        assert_eq!(name("HUAWEI FreeBuds Pro"), Some("FreeBuds Pro"));
        assert_eq!(name("HUAWEI FreeBuds Pro 3"), Some("FreeBuds Pro 3"));
        assert_eq!(name("HUAWEI FreeBuds SE 4 ANC"), Some("FreeBuds SE 4 ANC"));
        assert_eq!(name("HONOR Earbuds 2 Lite"), Some("HONOR Earbuds 2 Lite"));
        assert_eq!(name("HUAWEI FreeBuds Pro 9"), None);
        assert_eq!(name("AirPods Pro"), None);
        assert!(MODELS.iter().all(|m| find(m.name).is_some_and(|f| f.name == m.name)));
        assert_eq!(MODELS.iter().filter(|m| m.profile.tested).count(), 1);
    }
}
