//! Keyboard key names and their OS codes.
//!
//! Every key has a Linux evdev code and a Windows set-1 scancode. Games that
//! read DirectInput/raw input look at scancodes, so Windows output always sends
//! scancodes, never virtual-key codes.

use std::fmt;

use serde::{de, Deserialize, Deserializer, Serialize, Serializer};

/// A key definition.
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct KeyDef {
    /// Canonical lowercase name used in module files.
    pub name: &'static str,
    /// Text shown on keycaps.
    pub label: &'static str,
    /// Linux `KEY_*` code (input-event-codes.h).
    pub linux: u16,
    /// Windows set-1 scancode.
    pub scan: u16,
    /// Windows needs `KEYEVENTF_EXTENDEDKEY` (E0 prefix).
    pub extended: bool,
}

macro_rules! k {
    ($name:literal, $label:literal, $linux:expr, $scan:expr) => {
        KeyDef {
            name: $name,
            label: $label,
            linux: $linux,
            scan: $scan,
            extended: false,
        }
    };
    ($name:literal, $label:literal, $linux:expr, $scan:expr, ext) => {
        KeyDef {
            name: $name,
            label: $label,
            linux: $linux,
            scan: $scan,
            extended: true,
        }
    };
}

/// All supported keys. For non-extended keys the Linux code equals the set-1
/// scancode, which is why most rows repeat the number.
pub static KEYS: &[KeyDef] = &[
    k!("esc", "ESC", 1, 0x01),
    k!("1", "1", 2, 0x02),
    k!("2", "2", 3, 0x03),
    k!("3", "3", 4, 0x04),
    k!("4", "4", 5, 0x05),
    k!("5", "5", 6, 0x06),
    k!("6", "6", 7, 0x07),
    k!("7", "7", 8, 0x08),
    k!("8", "8", 9, 0x09),
    k!("9", "9", 10, 0x0A),
    k!("0", "0", 11, 0x0B),
    k!("minus", "-", 12, 0x0C),
    k!("equal", "=", 13, 0x0D),
    k!("backspace", "BKSP", 14, 0x0E),
    k!("tab", "TAB", 15, 0x0F),
    k!("q", "Q", 16, 0x10),
    k!("w", "W", 17, 0x11),
    k!("e", "E", 18, 0x12),
    k!("r", "R", 19, 0x13),
    k!("t", "T", 20, 0x14),
    k!("y", "Y", 21, 0x15),
    k!("u", "U", 22, 0x16),
    k!("i", "I", 23, 0x17),
    k!("o", "O", 24, 0x18),
    k!("p", "P", 25, 0x19),
    k!("lbracket", "[", 26, 0x1A),
    k!("rbracket", "]", 27, 0x1B),
    k!("enter", "ENTER", 28, 0x1C),
    k!("lctrl", "CTRL", 29, 0x1D),
    k!("a", "A", 30, 0x1E),
    k!("s", "S", 31, 0x1F),
    k!("d", "D", 32, 0x20),
    k!("f", "F", 33, 0x21),
    k!("g", "G", 34, 0x22),
    k!("h", "H", 35, 0x23),
    k!("j", "J", 36, 0x24),
    k!("k", "K", 37, 0x25),
    k!("l", "L", 38, 0x26),
    k!("semicolon", ";", 39, 0x27),
    k!("apostrophe", "'", 40, 0x28),
    k!("grave", "`", 41, 0x29),
    k!("lshift", "SHIFT", 42, 0x2A),
    k!("backslash", "\\", 43, 0x2B),
    k!("z", "Z", 44, 0x2C),
    k!("x", "X", 45, 0x2D),
    k!("c", "C", 46, 0x2E),
    k!("v", "V", 47, 0x2F),
    k!("b", "B", 48, 0x30),
    k!("n", "N", 49, 0x31),
    k!("m", "M", 50, 0x32),
    k!("comma", ",", 51, 0x33),
    k!("dot", ".", 52, 0x34),
    k!("slash", "/", 53, 0x35),
    k!("rshift", "RSHIFT", 54, 0x36),
    k!("npmul", "NP*", 55, 0x37),
    k!("lalt", "ALT", 56, 0x38),
    k!("space", "SPACE", 57, 0x39),
    k!("capslock", "CAPS", 58, 0x3A),
    k!("f1", "F1", 59, 0x3B),
    k!("f2", "F2", 60, 0x3C),
    k!("f3", "F3", 61, 0x3D),
    k!("f4", "F4", 62, 0x3E),
    k!("f5", "F5", 63, 0x3F),
    k!("f6", "F6", 64, 0x40),
    k!("f7", "F7", 65, 0x41),
    k!("f8", "F8", 66, 0x42),
    k!("f9", "F9", 67, 0x43),
    k!("f10", "F10", 68, 0x44),
    k!("numlock", "NUMLK", 69, 0x45),
    k!("scrolllock", "SCRLK", 70, 0x46),
    k!("np7", "NP7", 71, 0x47),
    k!("np8", "NP8", 72, 0x48),
    k!("np9", "NP9", 73, 0x49),
    k!("npminus", "NP-", 74, 0x4A),
    k!("np4", "NP4", 75, 0x4B),
    k!("np5", "NP5", 76, 0x4C),
    k!("np6", "NP6", 77, 0x4D),
    k!("npplus", "NP+", 78, 0x4E),
    k!("np1", "NP1", 79, 0x4F),
    k!("np2", "NP2", 80, 0x50),
    k!("np3", "NP3", 81, 0x51),
    k!("np0", "NP0", 82, 0x52),
    k!("npdot", "NP.", 83, 0x53),
    k!("f11", "F11", 87, 0x57),
    k!("f12", "F12", 88, 0x58),
    k!("npenter", "NPENT", 96, 0x1C, ext),
    k!("rctrl", "RCTRL", 97, 0x1D, ext),
    k!("npdiv", "NP/", 98, 0x35, ext),
    k!("ralt", "RALT", 100, 0x38, ext),
    k!("home", "HOME", 102, 0x47, ext),
    k!("up", "UP", 103, 0x48, ext),
    k!("pageup", "PGUP", 104, 0x49, ext),
    k!("left", "LEFT", 105, 0x4B, ext),
    k!("right", "RIGHT", 106, 0x4D, ext),
    k!("end", "END", 107, 0x4F, ext),
    k!("down", "DOWN", 108, 0x50, ext),
    k!("pagedown", "PGDN", 109, 0x51, ext),
    k!("insert", "INS", 110, 0x52, ext),
    k!("delete", "DEL", 111, 0x53, ext),
    k!("f13", "F13", 183, 0x64),
    k!("f14", "F14", 184, 0x65),
    k!("f15", "F15", 185, 0x66),
    k!("f16", "F16", 186, 0x67),
    k!("f17", "F17", 187, 0x68),
    k!("f18", "F18", 188, 0x69),
    k!("f19", "F19", 189, 0x6A),
    k!("f20", "F20", 190, 0x6B),
    k!("f21", "F21", 191, 0x6C),
    k!("f22", "F22", 192, 0x6D),
    k!("f23", "F23", 193, 0x6E),
    k!("f24", "F24", 194, 0x76),
];

const ALIASES: &[(&str, &str)] = &[
    ("shift", "lshift"),
    ("ctrl", "lctrl"),
    ("control", "lctrl"),
    ("alt", "lalt"),
    ("return", "enter"),
    ("escape", "esc"),
    ("del", "delete"),
    ("ins", "insert"),
    ("pgup", "pageup"),
    ("pgdn", "pagedown"),
    ("period", "dot"),
    ("tilde", "grave"),
];

/// A key, stored as a reference into [`KEYS`].
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Key(&'static KeyDef);

impl Key {
    /// Look up a key by name or alias, case-insensitive.
    pub fn parse(name: &str) -> Option<Key> {
        let lower = name.trim().to_ascii_lowercase();
        let canonical = ALIASES
            .iter()
            .find(|(a, _)| *a == lower)
            .map(|(_, c)| *c)
            .unwrap_or(&lower);
        KEYS.iter().find(|k| k.name == canonical).map(Key)
    }

    pub fn def(&self) -> &'static KeyDef {
        self.0
    }
    pub fn name(&self) -> &'static str {
        self.0.name
    }
    pub fn label(&self) -> &'static str {
        self.0.label
    }
    pub fn linux_code(&self) -> u16 {
        self.0.linux
    }
    pub fn win_scancode(&self) -> u16 {
        self.0.scan
    }
    pub fn win_extended(&self) -> bool {
        self.0.extended
    }
}

impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Key({})", self.0.name)
    }
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0.name)
    }
}

impl Serialize for Key {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.0.name)
    }
}

impl<'de> Deserialize<'de> for Key {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Key::parse(&s).ok_or_else(|| de::Error::custom(format!("unknown key name: {s:?}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn names_are_unique() {
        let mut seen = HashSet::new();
        for k in KEYS {
            assert!(seen.insert(k.name), "duplicate key {}", k.name);
        }
    }

    #[test]
    fn linux_codes_are_unique() {
        let mut seen = HashSet::new();
        for k in KEYS {
            assert!(seen.insert(k.linux), "duplicate linux code {}", k.linux);
        }
    }

    #[test]
    fn windows_scancodes_are_unique() {
        let mut seen = HashSet::new();
        for k in KEYS {
            assert!(
                seen.insert((k.scan, k.extended)),
                "duplicate scancode for {}",
                k.name
            );
        }
    }

    #[test]
    fn aliases_resolve() {
        assert_eq!(Key::parse("Shift").unwrap().name(), "lshift");
        assert_eq!(Key::parse("ALT").unwrap().linux_code(), 56);
        assert!(Key::parse("up").unwrap().win_extended());
        assert!(Key::parse("hyper").is_none());
        for (alias, target) in ALIASES {
            assert!(
                Key::parse(alias).is_some(),
                "alias {alias} -> {target} broken"
            );
        }
    }
}
