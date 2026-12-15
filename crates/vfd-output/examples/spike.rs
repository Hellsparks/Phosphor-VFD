//! M0 spike: create the virtual joystick and wiggle every output type.
//!
//! Linux:   cargo run -p vfd-output --example spike
//! Windows: cargo run -p vfd-output --example spike   (vJoy 2.2.x installed)
//!
//! Open a joystick tester (Linux: `jstest-gtk` or `evtest`; Windows: "Set up
//! USB game controllers" or vJoy Monitor) and watch buttons 1-8, the Z axis
//! sweep, and the hat circle. Press Ctrl+C to stop.

use std::thread::sleep;
use std::time::Duration;

use vfd_core::{Axis, HatDir, Key};

fn main() {
    tracing_subscriber_init();
    let mut out = vfd_output::open_default();
    let caps = out.capabilities();
    println!("backend: {}", caps.backend);
    println!(
        "joystick: {:?} ({} buttons, {} hats)",
        caps.joystick, caps.buttons, caps.hats
    );
    println!("keyboard: {:?}", caps.keyboard);
    println!("Starting in 3 s ...");
    sleep(Duration::from_secs(3));

    let report = |what: &str, r: vfd_output::Result<()>| {
        if let Err(e) = r {
            println!("  {what}: {e}");
        }
    };

    for round in 0.. {
        println!("round {round}");
        for b in 1..=8u8 {
            report("button", out.button(1, b, true));
            sleep(Duration::from_millis(120));
            report("button", out.button(1, b, false));
        }
        for step in 0..=20 {
            let v = step as f32 / 20.0;
            for a in [Axis::Z, Axis::Rx, Axis::Slider] {
                report("axis", out.axis(1, a, v));
            }
            sleep(Duration::from_millis(40));
        }
        for d in [HatDir::Up, HatDir::Right, HatDir::Down, HatDir::Left] {
            report("hat", out.hat(1, 1, Some(d)));
            sleep(Duration::from_millis(200));
        }
        report("hat", out.hat(1, 1, None));
        if round == 0 {
            // One harmless key: F13 is unbound in almost every game and desktop.
            let k = Key::parse("f13").unwrap();
            report("key", out.key(k, true));
            sleep(Duration::from_millis(40));
            report("key", out.key(k, false));
        }
        sleep(Duration::from_secs(1));
    }
}

fn tracing_subscriber_init() {
    // Keep the example dependency-free: log to stderr only on errors.
}
