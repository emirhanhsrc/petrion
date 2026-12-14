//! Writes every supported setting through the real device manager, checks that
//! the earbuds report the new value, then puts the original value back.
//! `cargo run --example exercise`

use perion_lib::device::{self, Action, Handle, Link};
use perion_lib::protocol::features::{DeviceData, Gesture, Setting, Side, Toggle};
use std::time::{Duration, Instant};

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRunLoopRun();
}

fn main() {
    std::thread::spawn(|| {
        let failures = run();
        std::thread::sleep(Duration::from_millis(400));
        std::process::exit(failures);
    });
    unsafe { CFRunLoopRun() }
}

fn check(handle: &Handle, label: &str, setting: Setting, ok: impl Fn(&DeviceData) -> bool) -> i32 {
    let result = handle.perform(Action::Set { setting });
    let good = result.is_ok() && ok(&handle.snapshot().data);
    println!("{} {label} {}", if good { "PASS" } else { "FAIL" }, result.err().unwrap_or_default());
    !good as i32
}

fn run() -> i32 {
    let handle = device::spawn(|_| {});
    let start = Instant::now();
    while handle.snapshot().link != Link::Connected || handle.snapshot().data.quality_priority.is_none() {
        if start.elapsed() > Duration::from_secs(25) {
            println!("never became ready: {:?}", handle.snapshot().link);
            return 1;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    let before = handle.snapshot().data;
    println!("{}", serde_json::to_string(&before).unwrap().replace(
        before.info.as_ref().and_then(|i| i.serial.as_deref()).unwrap_or("\u{1}"), "<serial>"));
    let mut failed = 0;

    if let Some(anc) = before.anc.clone() {
        for mode in [2u8, 0, 1] {
            failed += check(&handle, &format!("anc mode {mode}"), Setting::AncMode { mode }, |d| d.anc.as_ref().unwrap().mode == mode);
        }
        for level in [1u8, 0, 3, 2, anc.level] {
            failed += check(&handle, &format!("anc level {level}"), Setting::AncLevel { level }, |d| d.anc.as_ref().unwrap().level == level);
        }
        failed += check(&handle, "anc restore", Setting::AncMode { mode: anc.mode }, |d| d.anc.as_ref().unwrap().mode == anc.mode);
    }

    type Pick = fn(&DeviceData) -> Option<i8>;
    let gestures: [(&str, Gesture, Option<Side>, Pick, &[i8]); 6] = [
        ("double left", Gesture::DoubleTap, Some(Side::Left), |d| d.double_tap.as_ref()?.left, &[2]),
        ("double in-call", Gesture::DoubleTapCall, None, |d| d.double_tap.as_ref()?.in_call, &[-1]),
        ("triple right", Gesture::TripleTap, Some(Side::Right), |d| d.triple_tap.as_ref()?.right, &[7]),
        ("long press left", Gesture::LongPress, Some(Side::Left), |d| d.long_press.as_ref()?.left, &[10]),
        ("long cycle right", Gesture::LongCycle, Some(Side::Right), |d| d.long_cycle.as_ref()?.right, &[2]),
        ("swipe", Gesture::Swipe, None, |d| d.swipe, &[-1]),
    ];
    for (label, gesture, side, pick, values) in gestures {
        let Some(original) = pick(&before) else { continue };
        for code in values.iter().copied().chain([original]) {
            failed += check(&handle, &format!("{label} = {code}"), Setting::Gesture { gesture, side, code }, |d| pick(d) == Some(code));
        }
    }

    type Flag = fn(&DeviceData) -> Option<bool>;
    let toggles: [(Toggle, Flag); 3] = [
        (Toggle::AutoPause, |d| d.auto_pause),
        (Toggle::LowLatency, |d| d.low_latency),
        (Toggle::QualityPriority, |d| d.quality_priority),
    ];
    for (key, pick) in toggles {
        let Some(original) = pick(&before) else { continue };
        for value in [!original, original] {
            failed += check(&handle, &format!("{key:?} = {value}"), Setting::Toggle { key, value }, |d| pick(d) == Some(value));
        }
    }

    if let Some(eq) = before.eq.clone() {
        let bands: Vec<i8> = vec![30, 20, 10, 0, 0, 0, 0, 10, 20, 30];
        let expected = bands.clone();
        failed += check(&handle, "eq create", Setting::EqSave { id: None, name: "Test".into(), bands }, |d| {
            d.eq.as_ref().unwrap().custom.iter().any(|c| c.name == "Test" && c.bands == expected)
        });
        let id = handle.snapshot().data.eq.and_then(|e| e.custom.iter().find(|c| c.name == "Test").map(|c| c.id));
        for preset in [1u8, 2, 3, 9] {
            failed += check(&handle, &format!("eq built-in {preset}"), Setting::EqSelect { id: preset }, |d| d.eq.as_ref().unwrap().current == preset);
        }
        if let Some(id) = id {
            failed += check(&handle, "eq select custom", Setting::EqSelect { id }, |d| d.eq.as_ref().unwrap().current == id);
            failed += check(&handle, "eq delete", Setting::EqDelete { id }, |d| d.eq.as_ref().unwrap().custom.iter().all(|c| c.id != id));
        }
        failed += check(&handle, "eq restore", Setting::EqSelect { id: eq.current }, |d| d.eq.as_ref().unwrap().current == eq.current);
    }
    println!("{failed} failure(s)");
    failed
}
