//! Fake ship for testing panels without the game (`VFD_TELEMETRY=mock`).

use std::collections::HashMap;
use std::time::Duration;

use tokio::sync::mpsc;
use vfd_core::protocol::Signal;

use crate::{status, Event};

pub async fn run(tx: mpsc::Sender<Event>) {
    let _ = tx
        .send(status("mock", "Synthetic ship data (VFD_TELEMETRY=mock)."))
        .await;
    let mut t: u64 = 0;
    loop {
        let s = t as f64 / 10.0; // seconds
        let gear = match (t / 10) % 16 {
            0..=5 => "retracted",
            6 => "deploying",
            7..=13 => "deployed",
            _ => "retracting",
        };
        let mut m: HashMap<String, Signal> = HashMap::new();
        let mut set = |k: &str, v: Signal| {
            m.insert(k.to_string(), v);
        };
        set("ship", Signal::Text("RSI_Perseus".into()));
        set("in_ship", Signal::Bool(true));
        set("seated", Signal::Bool(true));
        set("gear", Signal::Text(gear.into()));
        set("landed", Signal::Bool(gear == "deployed"));
        set("lights", Signal::Bool((t / 40) % 2 == 0));
        set(
            "mode",
            Signal::Text(
                if (t / 120) % 2 == 0 {
                    "scm"
                } else {
                    "navigation"
                }
                .into(),
            ),
        );
        set("ifcs.coupled", Signal::Bool((t / 70) % 3 != 0));
        set("ifcs.esp", Signal::Bool(true));
        for (i, p) in ["powerplants", "engines", "weapons", "shield_emitters"]
            .iter()
            .enumerate()
        {
            set(
                &format!("power.{p}"),
                Signal::Bool((t / 90 + i as u64) % 5 != 0),
            );
        }
        set("fuel", Signal::Num(1.0 - (s / 600.0) % 1.0));
        set("qfuel", Signal::Num(0.8));
        set("speed", Signal::Num(180.0 + 120.0 * (s / 4.0).sin()));
        set("boost.reserve", Signal::Num(0.5 + 0.5 * (s / 7.0).sin()));
        set("hull", Signal::Num(0.92));
        set("shield", Signal::Num(0.75 + 0.25 * (s / 5.0).cos()));
        for i in 0..4 {
            set(
                &format!("shield.{i}"),
                Signal::Num((0.6 + 0.4 * (s / 3.0 + i as f64).sin()).clamp(0.0, 1.0)),
            );
        }
        let ann = |phase: u64| {
            if (t / 50 + phase) % 6 == 0 {
                "minor_on"
            } else {
                "nominal"
            }
        };
        set("ann.pwr", Signal::Text(ann(0).into()));
        set("ann.shld", Signal::Text(ann(2).into()));
        set(
            "ann.prox",
            Signal::Text(
                if (t / 30) % 7 == 0 {
                    "major_on"
                } else {
                    "nominal"
                }
                .into(),
            ),
        );
        set("decoy", Signal::Num(48.0 - (t / 100 % 48) as f64));
        set("noise", Signal::Num(20.0));
        if tx
            .send(Event::Frame {
                aliases: m,
                raw: HashMap::new(),
            })
            .await
            .is_err()
        {
            return;
        }
        t += 1;
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}
