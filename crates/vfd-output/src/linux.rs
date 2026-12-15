//! Linux backend: two uinput devices.
//!
//! Needs write access to `/dev/uinput`. The packaged udev rule
//! (`packaging/linux/70-phosphor-vfd.rules`) grants it to the logged-in user.
//! uinput lives in the kernel, so this works the same on Wayland and X11, and
//! Wine/Proton sees the joystick like any USB stick.

use evdev::uinput::VirtualDevice;
use evdev::{
    AbsInfo, AbsoluteAxisCode, AttributeSet, BusType, EventType, InputEvent, InputId, KeyCode,
    UinputAbsSetup,
};
use vfd_core::keys::KEYS;
use vfd_core::{Axis, HatDir, Key};

use crate::{scale, Capabilities, OutputError, OutputSink, Result};

/// 16 classic joystick buttons (BTN_TRIGGER..BTN_DEAD) + 40 BTN_TRIGGER_HAPPY.
pub const BUTTONS: u8 = 56;
pub const HATS: u8 = 2;
const AXIS_MAX: i32 = 32767;

/// pid.codes test VID/PID, used until the project has its own.
const VENDOR: u16 = 0x1209;
const PRODUCT: u16 = 0x0001;

pub fn button_code(n: u8) -> Option<KeyCode> {
    match n {
        1..=16 => Some(KeyCode(0x120 + (n as u16 - 1))),
        17..=56 => Some(KeyCode(0x2c0 + (n as u16 - 17))),
        _ => None,
    }
}

pub fn axis_code(a: Axis) -> AbsoluteAxisCode {
    match a {
        Axis::X => AbsoluteAxisCode::ABS_X,
        Axis::Y => AbsoluteAxisCode::ABS_Y,
        Axis::Z => AbsoluteAxisCode::ABS_Z,
        Axis::Rx => AbsoluteAxisCode::ABS_RX,
        Axis::Ry => AbsoluteAxisCode::ABS_RY,
        Axis::Rz => AbsoluteAxisCode::ABS_RZ,
        Axis::Slider => AbsoluteAxisCode::ABS_THROTTLE,
        Axis::Dial => AbsoluteAxisCode::ABS_RUDDER,
    }
}

fn hat_codes(hat: u8) -> Option<(AbsoluteAxisCode, AbsoluteAxisCode)> {
    match hat {
        1 => Some((AbsoluteAxisCode::ABS_HAT0X, AbsoluteAxisCode::ABS_HAT0Y)),
        2 => Some((AbsoluteAxisCode::ABS_HAT1X, AbsoluteAxisCode::ABS_HAT1Y)),
        _ => None,
    }
}

pub struct UinputSink {
    joy: VirtualDevice,
    kbd: VirtualDevice,
}

impl UinputSink {
    pub fn open() -> Result<Self> {
        let map = |e: std::io::Error| {
            if e.kind() == std::io::ErrorKind::PermissionDenied
                || e.kind() == std::io::ErrorKind::NotFound
            {
                OutputError::JoystickUnavailable(format!(
                    "{e}. Is /dev/uinput writable? Install the udev rule from packaging/linux"
                ))
            } else {
                OutputError::Io(e)
            }
        };

        let mut buttons = AttributeSet::<KeyCode>::new();
        for n in 1..=BUTTONS {
            buttons.insert(button_code(n).expect("in range"));
        }
        let axis_info = AbsInfo::new(0, 0, AXIS_MAX, 0, 0, 0);
        let hat_info = AbsInfo::new(0, -1, 1, 0, 0, 0);
        let mut builder = VirtualDevice::builder()
            .map_err(map)?
            .name("Phosphor VFD Joystick")
            .input_id(InputId::new(BusType::BUS_USB, VENDOR, PRODUCT, 2))
            .with_keys(&buttons)
            .map_err(map)?;
        for a in Axis::ALL {
            builder = builder
                .with_absolute_axis(&UinputAbsSetup::new(axis_code(a), axis_info))
                .map_err(map)?;
        }
        for h in 1..=HATS {
            let (x, y) = hat_codes(h).expect("in range");
            builder = builder
                .with_absolute_axis(&UinputAbsSetup::new(x, hat_info))
                .map_err(map)?
                .with_absolute_axis(&UinputAbsSetup::new(y, hat_info))
                .map_err(map)?;
        }
        let joy = builder.build().map_err(map)?;

        let keys: AttributeSet<KeyCode> = KEYS.iter().map(|k| KeyCode(k.linux)).collect();
        let kbd = VirtualDevice::builder()
            .map_err(map)?
            .name("Phosphor VFD Keyboard")
            .input_id(InputId::new(BusType::BUS_USB, VENDOR, PRODUCT + 1, 2))
            .with_keys(&keys)
            .map_err(map)?
            .build()
            .map_err(map)?;

        tracing::info!("uinput joystick and keyboard created");
        Ok(UinputSink { joy, kbd })
    }
}

fn check_device(device: u8) -> Result<()> {
    // One uinput joystick for now; more devices come when 56 buttons run out.
    if device == 1 {
        Ok(())
    } else {
        Err(OutputError::OutOfRange(format!(
            "joystick device {device} (Linux supports 1)"
        )))
    }
}

impl OutputSink for UinputSink {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            backend: "uinput".into(),
            joystick: Some("Phosphor VFD Joystick".into()),
            keyboard: Some("Phosphor VFD Keyboard".into()),
            buttons: BUTTONS,
            hats: HATS,
        }
    }

    fn button(&mut self, device: u8, button: u8, down: bool) -> Result<()> {
        check_device(device)?;
        let code = button_code(button)
            .ok_or_else(|| OutputError::OutOfRange(format!("button {button} (max {BUTTONS})")))?;
        self.joy
            .emit(&[InputEvent::new(EventType::KEY.0, code.0, down as i32)])?;
        Ok(())
    }

    fn axis(&mut self, device: u8, axis: Axis, value: f32) -> Result<()> {
        check_device(device)?;
        let v = scale(value, 0, AXIS_MAX);
        self.joy
            .emit(&[InputEvent::new(EventType::ABSOLUTE.0, axis_code(axis).0, v)])?;
        Ok(())
    }

    fn hat(&mut self, device: u8, hat: u8, dir: Option<HatDir>) -> Result<()> {
        check_device(device)?;
        let (cx, cy) =
            hat_codes(hat).ok_or_else(|| OutputError::OutOfRange(format!("hat {hat}")))?;
        let (x, y) = match dir {
            None => (0, 0),
            Some(HatDir::Up) => (0, -1),
            Some(HatDir::Down) => (0, 1),
            Some(HatDir::Left) => (-1, 0),
            Some(HatDir::Right) => (1, 0),
        };
        self.joy.emit(&[
            InputEvent::new(EventType::ABSOLUTE.0, cx.0, x),
            InputEvent::new(EventType::ABSOLUTE.0, cy.0, y),
        ])?;
        Ok(())
    }

    fn key(&mut self, key: Key, down: bool) -> Result<()> {
        self.kbd.emit(&[InputEvent::new(
            EventType::KEY.0,
            key.linux_code(),
            down as i32,
        )])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_codes_cover_range() {
        assert_eq!(button_code(1), Some(KeyCode::BTN_TRIGGER));
        assert_eq!(button_code(17), Some(KeyCode::BTN_TRIGGER_HAPPY1));
        assert_eq!(button_code(56), Some(KeyCode::BTN_TRIGGER_HAPPY40));
        assert_eq!(button_code(0), None);
        assert_eq!(button_code(57), None);
    }
}
