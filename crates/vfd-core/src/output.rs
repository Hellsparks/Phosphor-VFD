use serde::{Deserialize, Serialize};

use crate::keys::Key;

/// Joystick axis. Names follow DirectInput / Linux evdev conventions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Axis {
    X,
    Y,
    Z,
    Rx,
    Ry,
    Rz,
    /// Slider 0 (Linux: ABS_THROTTLE).
    Slider,
    /// Slider 1 / dial (Linux: ABS_RUDDER).
    Dial,
}

impl Axis {
    pub const ALL: [Axis; 8] = [
        Axis::X,
        Axis::Y,
        Axis::Z,
        Axis::Rx,
        Axis::Ry,
        Axis::Rz,
        Axis::Slider,
        Axis::Dial,
    ];
}

/// Four-way hat direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HatDir {
    Up,
    Right,
    Down,
    Left,
}

/// One step of a macro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MacroStep {
    #[serde(default)]
    pub keys: Vec<Key>,
    /// How long the keys stay down. Defaults to 40 ms.
    #[serde(default)]
    pub hold_ms: Option<u32>,
    /// Pause after this step.
    #[serde(default)]
    pub delay_ms: Option<u32>,
}

fn dev1() -> u8 {
    1
}

/// What a control fires. Tagged by `out` in JSON:
///
/// ```json
/// {"out":"joy_button","button":4}
/// {"out":"axis","axis":"z"}
/// {"out":"hat","dir":"up"}
/// {"out":"keys","keys":["lalt","d"]}
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "out", rename_all = "snake_case")]
pub enum Output {
    JoyButton {
        #[serde(default = "dev1")]
        device: u8,
        button: u8,
    },
    Axis {
        #[serde(default = "dev1")]
        device: u8,
        axis: Axis,
        /// Flip the direction (value 1.0 becomes axis minimum).
        #[serde(default)]
        invert: bool,
    },
    Hat {
        #[serde(default = "dev1")]
        device: u8,
        #[serde(default = "dev1")]
        hat: u8,
        dir: HatDir,
    },
    Keys {
        keys: Vec<Key>,
    },
    Macro {
        steps: Vec<MacroStep>,
    },
    None,
}

impl Output {
    pub fn is_analog(&self) -> bool {
        matches!(self, Output::Axis { .. })
    }

    /// Short label shown on the control, e.g. `JOY 04`, `AXIS Z`, `KEY ALT+D`.
    pub fn short_label(&self) -> String {
        match self {
            Output::JoyButton { device, button } if *device == 1 => format!("JOY {button:02}"),
            Output::JoyButton { device, button } => format!("J{device} {button:02}"),
            Output::Axis { axis, .. } => format!("AXIS {}", format!("{axis:?}").to_uppercase()),
            Output::Hat { hat, dir, .. } => {
                format!("HAT{hat} {}", format!("{dir:?}").to_uppercase())
            }
            Output::Keys { keys } => format!(
                "KEY {}",
                keys.iter().map(|k| k.label()).collect::<Vec<_>>().join("+")
            ),
            Output::Macro { steps } => format!("MACRO {}", steps.len()),
            Output::None => String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_tagged_outputs() {
        let o: Output = serde_json::from_str(r#"{"out":"joy_button","button":4}"#).unwrap();
        assert_eq!(
            o,
            Output::JoyButton {
                device: 1,
                button: 4
            }
        );
        let o: Output = serde_json::from_str(r#"{"out":"axis","axis":"rz"}"#).unwrap();
        assert!(o.is_analog());
        let o: Output = serde_json::from_str(r#"{"out":"keys","keys":["lalt","d"]}"#).unwrap();
        assert_eq!(o.short_label(), "KEY ALT+D");
        assert_eq!(
            Output::JoyButton {
                device: 1,
                button: 4
            }
            .short_label(),
            "JOY 04"
        );
    }
}
