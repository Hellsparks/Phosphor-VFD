//! Output backends.
//!
//! [`OutputSink`] is the one interface the engine talks to. Values are already
//! normalised: buttons are 1-based, axes are `0.0..=1.0`.
//!
//! | OS      | Joystick                          | Keyboard                     |
//! |---------|-----------------------------------|------------------------------|
//! | Linux   | uinput device "Phosphor VFD Joystick" | uinput device "Phosphor VFD Keyboard" |
//! | Windows | vJoy driver 2.2.x (`vjoy` crate)  | `SendInput` with scancodes   |
//!
//! [`LogSink`] works everywhere and is used for tests and `--dry-run`.

use vfd_core::{Axis, HatDir, Key};

#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(windows)]
pub mod windows;

#[derive(Debug, thiserror::Error)]
pub enum OutputError {
    #[error("joystick output unavailable: {0}")]
    JoystickUnavailable(String),
    #[error("keyboard output unavailable: {0}")]
    KeyboardUnavailable(String),
    #[error("{0} is out of range")]
    OutOfRange(String),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Other(String),
}

pub type Result<T> = std::result::Result<T, OutputError>;

/// What the backend can do right now, shown in the host UI.
#[derive(Debug, Clone, Default)]
pub struct Capabilities {
    pub backend: String,
    pub joystick: Option<String>,
    pub keyboard: Option<String>,
    pub buttons: u8,
    pub hats: u8,
}

pub trait OutputSink: Send {
    fn capabilities(&self) -> Capabilities;
    /// `button` is 1-based.
    fn button(&mut self, device: u8, button: u8, down: bool) -> Result<()>;
    /// `value` is `0.0..=1.0`.
    fn axis(&mut self, device: u8, axis: Axis, value: f32) -> Result<()>;
    /// `None` centres the hat.
    fn hat(&mut self, device: u8, hat: u8, dir: Option<HatDir>) -> Result<()>;
    fn key(&mut self, key: Key, down: bool) -> Result<()>;
}

/// Prints every event. Never fails.
#[derive(Debug, Default)]
pub struct LogSink {
    pub events: Vec<String>,
    pub keep: bool,
}

impl LogSink {
    pub fn recording() -> Self {
        LogSink {
            events: Vec::new(),
            keep: true,
        }
    }
    fn log(&mut self, s: String) {
        tracing::info!(target: "vfd::output", "{s}");
        if self.keep {
            self.events.push(s);
        }
    }
}

impl OutputSink for LogSink {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            backend: "log (dry run)".into(),
            joystick: Some("log".into()),
            keyboard: Some("log".into()),
            buttons: 128,
            hats: 4,
        }
    }
    fn button(&mut self, device: u8, button: u8, down: bool) -> Result<()> {
        self.log(format!(
            "joy{device} b{button} {}",
            if down { "down" } else { "up" }
        ));
        Ok(())
    }
    fn axis(&mut self, device: u8, axis: Axis, value: f32) -> Result<()> {
        self.log(format!("joy{device} {axis:?} {value:.3}"));
        Ok(())
    }
    fn hat(&mut self, device: u8, hat: u8, dir: Option<HatDir>) -> Result<()> {
        self.log(format!("joy{device} hat{hat} {dir:?}"));
        Ok(())
    }
    fn key(&mut self, key: Key, down: bool) -> Result<()> {
        self.log(format!(
            "key {} {}",
            key.name(),
            if down { "down" } else { "up" }
        ));
        Ok(())
    }
}

/// Clamp and scale `0.0..=1.0` to an integer range.
pub fn scale(value: f32, min: i32, max: i32) -> i32 {
    let v = if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    };
    min + ((max - min) as f32 * v).round() as i32
}

/// Open the best backend for this OS. Falls back to [`LogSink`] with a warning
/// if the platform backend cannot start (no uinput access, no vJoy driver).
pub fn open_default() -> Box<dyn OutputSink> {
    #[cfg(target_os = "linux")]
    {
        match linux::UinputSink::open() {
            Ok(s) => return Box::new(s),
            Err(e) => tracing::warn!("uinput unavailable, using log output: {e}"),
        }
    }
    #[cfg(windows)]
    {
        return Box::new(windows::WindowsSink::open());
    }
    #[allow(unreachable_code)]
    Box::new(LogSink::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_clamps() {
        assert_eq!(scale(0.0, 0, 32767), 0);
        assert_eq!(scale(1.0, 0, 32767), 32767);
        assert_eq!(scale(2.0, 0, 100), 100);
        assert_eq!(scale(f32::NAN, 0, 100), 0);
        assert_eq!(scale(0.5, 1, 32768), 16385);
    }
}
