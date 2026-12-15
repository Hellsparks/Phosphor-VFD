//! Windows backend: vJoy for the joystick, `SendInput` scancodes for keys.
//!
//! vJoy is optional. Without the driver the host still runs, keys still work,
//! and joystick outputs return [`OutputError::JoystickUnavailable`].

use std::mem::size_of;

use ::windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
    KEYEVENTF_SCANCODE, VIRTUAL_KEY,
};
use vfd_core::{Axis, HatDir, Key};
use vjoy::{ButtonState, FourWayHat, HatState, VJoy};

use crate::{scale, Capabilities, OutputError, OutputSink, Result};

/// vJoy axis range.
const AXIS_MAX: i32 = 32768;

fn hid_usage(a: Axis) -> u32 {
    match a {
        Axis::X => 0x30,
        Axis::Y => 0x31,
        Axis::Z => 0x32,
        Axis::Rx => 0x33,
        Axis::Ry => 0x34,
        Axis::Rz => 0x35,
        Axis::Slider => 0x36,
        Axis::Dial => 0x37,
    }
}

pub struct WindowsSink {
    vjoy: Option<VJoy>,
    vjoy_error: Option<String>,
}

impl WindowsSink {
    pub fn open() -> Self {
        match VJoy::from_default_dll_location() {
            Ok(v) => {
                tracing::info!("vJoy found with {} device(s)", v.devices().count());
                WindowsSink {
                    vjoy: Some(v),
                    vjoy_error: None,
                }
            }
            Err(e) => {
                tracing::warn!("vJoy not available, keys only: {e}");
                WindowsSink {
                    vjoy: None,
                    vjoy_error: Some(e.to_string()),
                }
            }
        }
    }

    fn vjoy(&mut self) -> Result<&mut VJoy> {
        let err = self.vjoy_error.clone();
        self.vjoy.as_mut().ok_or_else(|| {
            OutputError::JoystickUnavailable(format!(
                "vJoy driver 2.2.x not installed ({})",
                err.unwrap_or_default()
            ))
        })
    }

    /// Apply `f` to device `id`, then push that device's state to the driver.
    fn with_device(
        &mut self,
        id: u8,
        f: impl FnOnce(&mut vjoy::Device) -> Result<()>,
    ) -> Result<()> {
        let vjoy = self.vjoy()?;
        let dev = vjoy
            .get_device_state_mut(id as u32)
            .map_err(|e| OutputError::OutOfRange(format!("vJoy device {id}: {e}")))?;
        f(dev)?;
        let snapshot = dev.clone();
        vjoy.update_device_state(&snapshot)
            .map_err(|e| OutputError::Other(format!("vJoy update: {e}")))
    }
}

impl OutputSink for WindowsSink {
    fn capabilities(&self) -> Capabilities {
        let (joystick, buttons, hats) = match &self.vjoy {
            Some(v) => match v.devices().next() {
                Some(d) => (
                    Some(format!("vJoy #{}", d.id())),
                    d.num_buttons().min(128) as u8,
                    d.num_hats().min(4) as u8,
                ),
                None => (None, 0, 0),
            },
            None => (None, 0, 0),
        };
        Capabilities {
            backend: "vJoy + SendInput".into(),
            joystick,
            keyboard: Some("SendInput (scancodes)".into()),
            buttons,
            hats,
        }
    }

    fn button(&mut self, device: u8, button: u8, down: bool) -> Result<()> {
        self.with_device(device, |d| {
            let state = if down {
                ButtonState::Pressed
            } else {
                ButtonState::Released
            };
            d.set_button(button, state)
                .map_err(|e| OutputError::OutOfRange(format!("button {button}: {e}")))
        })
    }

    fn axis(&mut self, device: u8, axis: Axis, value: f32) -> Result<()> {
        let usage = hid_usage(axis);
        let v = scale(value, 0, AXIS_MAX);
        self.with_device(device, |d| {
            let index = d
                .axes_mut()
                .position(|a| a.hid_usage() == usage)
                .ok_or_else(|| {
                    OutputError::OutOfRange(format!("axis {axis:?} is not enabled in vJoy Config"))
                })?;
            d.set_axis(index as u32 + 1, v)
                .map_err(|e| OutputError::Other(format!("axis {axis:?}: {e}")))
        })
    }

    fn hat(&mut self, device: u8, hat: u8, dir: Option<HatDir>) -> Result<()> {
        self.with_device(device, |d| {
            let state = match d.hat_type() {
                HatState::Discrete(_) => HatState::Discrete(match dir {
                    None => FourWayHat::Centered,
                    Some(HatDir::Up) => FourWayHat::North,
                    Some(HatDir::Right) => FourWayHat::East,
                    Some(HatDir::Down) => FourWayHat::South,
                    Some(HatDir::Left) => FourWayHat::West,
                }),
                HatState::Continuous(_) => HatState::Continuous(match dir {
                    None => u32::MAX,
                    Some(HatDir::Up) => 0,
                    Some(HatDir::Right) => 9000,
                    Some(HatDir::Down) => 18000,
                    Some(HatDir::Left) => 27000,
                }),
            };
            d.set_hat(hat, state)
                .map_err(|e| OutputError::OutOfRange(format!("hat {hat}: {e}")))
        })
    }

    fn key(&mut self, key: Key, down: bool) -> Result<()> {
        let mut flags = KEYEVENTF_SCANCODE;
        if key.win_extended() {
            flags |= KEYEVENTF_EXTENDEDKEY;
        }
        if !down {
            flags |= KEYEVENTF_KEYUP;
        }
        let input = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: key.win_scancode(),
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        // SAFETY: one fully initialised INPUT, size matches the struct.
        let sent = unsafe { SendInput(&[input], size_of::<INPUT>() as i32) };
        if sent == 1 {
            Ok(())
        } else {
            Err(OutputError::KeyboardUnavailable(
                "SendInput was blocked (is the game running as administrator?)".into(),
            ))
        }
    }
}
