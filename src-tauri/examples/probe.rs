//! Read-only protocol probe against the paired FreeBuds 6i.
//! `cargo run --example probe` sends read requests and dumps the replies.
//! Extra arguments `cmd:type=hex` are sent as raw writes, e.g. `2b10:1=01`.

use perion_lib::protocol::frame::{Decoder, Package};
use perion_lib::transport::{self, Event};
use std::sync::mpsc;
use std::time::Duration;

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRunLoopRun();
}

fn main() {
    std::thread::spawn(|| {
        run();
        std::thread::sleep(Duration::from_millis(400));
        std::process::exit(0);
    });
    unsafe { CFRunLoopRun() }
}

fn reads() -> Vec<Package> {
    let r = |a, b, p: &[u8]| Package::read([a, b], p.iter().copied());
    vec![
        r(0x01, 0x08, &[1, 2, 3]),
        r(0x01, 0x07, &(0..32).collect::<Vec<_>>()),
        r(0x2b, 0x2a, &[1, 2]),
        r(0x01, 0x20, &[1, 2]),
        r(0x01, 0x26, &[1, 2]),
        r(0x2b, 0x17, &[1, 2]),
        r(0x2b, 0x19, &[1, 2]),
        r(0x2b, 0x1f, &[1, 2]),
        r(0x2b, 0x11, &[1]),
        r(0x2b, 0x6c, &[2]),
        r(0x2b, 0xa3, &[1]),
        r(0x2b, 0x4a, &[1, 2, 3, 4, 5, 6, 7, 8]),
    ]
}

fn parse_write(arg: &str) -> Package {
    let (cmd, rest) = arg.split_once(':').expect("cmd:type=hex");
    let cmd = u16::from_str_radix(cmd, 16).unwrap().to_be_bytes();
    let params = rest
        .split(',')
        .map(|p| {
            let (kind, hex) = p.split_once('=').expect("type=hex");
            let value = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect();
            (kind.parse().unwrap(), value)
        })
        .collect();
    Package::new(cmd, params)
}

fn run() {
    println!("power_on={}", transport::power_on());
    let devices = transport::paired_devices();
    let Some(device) = devices.iter().find(|d| d.name.contains("FreeBuds 6i")) else {
        println!("no FreeBuds 6i among {} paired devices", devices.len());
        return;
    };
    println!("found {} connected={}", device.name, device.connected);
    let (tx, rx) = mpsc::channel();
    transport::set_event_sink(tx, |e| e);
    let session = transport::open(&device.address, 0);
    match rx.recv_timeout(Duration::from_secs(10)) {
        Ok(Event::Opened { status: 0, .. }) => println!("channel open"),
        other => return println!("open failed: {other:?}"),
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let packages = if args.is_empty() { reads() } else { args.iter().map(|a| parse_write(a)).collect() };
    let mut decoder = Decoder::default();
    for package in packages {
        println!("TX {:02x}{:02x}", package.cmd[0], package.cmd[1]);
        transport::write(session, &package.encode());
        while let Ok(event) = rx.recv_timeout(Duration::from_millis(600)) {
            if let Event::Data { bytes, .. } = event {
                for reply in decoder.feed(&bytes) {
                    let params: Vec<String> = reply
                        .params
                        .iter()
                        .map(|(t, v)| {
                            let hex: String = v.iter().map(|b| format!("{b:02x}")).collect();
                            format!("{t}={hex}")
                        })
                        .collect();
                    println!("  RX {:02x}{:02x} {}", reply.cmd[0], reply.cmd[1], params.join(" "));
                }
            }
        }
    }
    transport::close(session);
}
