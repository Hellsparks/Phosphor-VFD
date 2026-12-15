//! WebSocket messages. JSON, one object per frame, tagged by `t`.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::module::{Module, ModuleInfo};
use crate::output::HatDir;
use crate::output::Output;

/// Panel to host.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum ClientMsg {
    /// First message. `key` is the access key from the pairing link,
    /// `device` a display name, `token` a random id the panel keeps forever.
    Hello {
        key: String,
        device: String,
        #[serde(default)]
        token: String,
    },
    /// Button or hold went down/up.
    Press { id: String, down: bool },
    /// Toggle or rocker changed.
    Toggle { id: String, on: bool },
    /// Slider moved. `v` is 0.0..=1.0.
    Axis { id: String, v: f32 },
    /// D-pad direction down/up.
    Dir { id: String, dir: HatDir, down: bool },
    /// Latency probe; echoed as `pong`.
    Ping { n: u64 },
    /// Editor: fire an output directly, optionally after a delay (bind helper).
    Test {
        output: Output,
        #[serde(default)]
        delay_ms: u32,
    },
    /// Editor: list the module library.
    ListModules,
    /// Editor: fetch one module to edit.
    GetModule { id: String },
    /// Editor: validate and store a module; `activate` also loads it on every panel.
    SaveModule {
        module: Box<Module>,
        #[serde(default)]
        activate: bool,
    },
}

/// A control's shared value.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    On(bool),
    Level(f32),
}

/// A game value from telemetry: a switch, a number or an enum name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Signal {
    Bool(bool),
    Num(f64),
    Text(String),
}

/// Host to panel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum ServerMsg {
    Welcome {
        host: String,
        output: String,
        module: Box<Module>,
        state: HashMap<String, Value>,
        /// Current game signals; empty when no game is connected.
        #[serde(default)]
        signals: HashMap<String, Signal>,
        /// Telemetry link: "off", "searching", "waiting" (game up, no frames yet), "live".
        #[serde(default)]
        game: String,
    },
    /// Changed game signals since the last message. `gone` lists signals that
    /// no longer exist (e.g. ship values after leaving the seat).
    Signals {
        values: HashMap<String, Signal>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        gone: Vec<String>,
    },
    /// Telemetry link state changed; see `Welcome::game`.
    Game {
        state: String,
    },
    /// The active module changed; panels rebuild in place.
    Module {
        module: Box<Module>,
        state: HashMap<String, Value>,
    },
    /// Another device (or this one) changed a shared value.
    State {
        id: String,
        value: Value,
    },
    /// Something was fired; panels show it in the log strip.
    Fired {
        label: String,
    },
    Pong {
        n: u64,
    },
    Modules {
        active: String,
        modules: Vec<ModuleInfo>,
    },
    ModuleData {
        module: Box<Module>,
    },
    Saved {
        id: String,
    },
    /// Key was fine; waiting for someone to approve this device on the host.
    Pending {
        id: String,
    },
    Error {
        msg: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_client() {
        let m: ClientMsg = serde_json::from_str(r#"{"t":"axis","id":"thr","v":0.5}"#).unwrap();
        assert_eq!(
            m,
            ClientMsg::Axis {
                id: "thr".into(),
                v: 0.5
            }
        );
        let m: ClientMsg =
            serde_json::from_str(r#"{"t":"dir","id":"shd","dir":"up","down":true}"#).unwrap();
        assert!(matches!(
            m,
            ClientMsg::Dir {
                dir: HatDir::Up,
                ..
            }
        ));
    }

    #[test]
    fn value_is_untagged() {
        assert_eq!(serde_json::to_string(&Value::On(true)).unwrap(), "true");
        assert_eq!(serde_json::to_string(&Value::Level(0.25)).unwrap(), "0.25");
    }
}
