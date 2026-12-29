//! Physical positions shared by the editor, the input buffer and focus recovery.
use KeyCode::*;
use bevy::prelude::KeyCode;

pub const DEFAULTS: [KeyCode; 10] = [
    KeyW, KeyA, KeyS, KeyD, Space, ArrowUp, ArrowLeft, ArrowDown, ArrowRight, Enter,
];

const CODES: &[(&str, KeyCode)] = &[
    ("A", KeyA),
    ("B", KeyB),
    ("C", KeyC),
    ("D", KeyD),
    ("E", KeyE),
    ("F", KeyF),
    ("G", KeyG),
    ("H", KeyH),
    ("I", KeyI),
    ("J", KeyJ),
    ("K", KeyK),
    ("L", KeyL),
    ("M", KeyM),
    ("N", KeyN),
    ("O", KeyO),
    ("Q", KeyQ),
    ("R", KeyR),
    ("S", KeyS),
    ("T", KeyT),
    ("U", KeyU),
    ("V", KeyV),
    ("W", KeyW),
    ("X", KeyX),
    ("Y", KeyY),
    ("Z", KeyZ),
    ("0", Digit0),
    ("3", Digit3),
    ("5", Digit5),
    ("6", Digit6),
    ("7", Digit7),
    ("8", Digit8),
    ("9", Digit9),
    ("N0", Numpad0),
    ("N1", Numpad1),
    ("N2", Numpad2),
    ("N3", Numpad3),
    ("N4", Numpad4),
    ("N5", Numpad5),
    ("N6", Numpad6),
    ("N7", Numpad7),
    ("N8", Numpad8),
    ("N9", Numpad9),
    ("Space", Space),
    ("Enter", Enter),
    ("←", ArrowLeft),
    ("↑", ArrowUp),
    ("→", ArrowRight),
    ("↓", ArrowDown),
    ("LShift", ShiftLeft),
    ("RShift", ShiftRight),
    ("LCtrl", ControlLeft),
    ("RCtrl", ControlRight),
    (",", Comma),
    (".", Period),
    ("/", Slash),
    (";", Semicolon),
];

pub fn name(key: KeyCode) -> Option<&'static str> {
    CODES.iter().find(|(_, k)| *k == key).map(|(v, _)| *v)
}

pub fn defaults() -> [String; 10] {
    DEFAULTS.map(|k| name(k).unwrap().to_owned())
}

pub fn decode(names: &[String; 10]) -> Option<[KeyCode; 10]> {
    let mut keys = DEFAULTS;
    for (i, label) in names.iter().enumerate() {
        let key = CODES.iter().find(|(n, _)| *n == label.as_str())?.1;
        if keys[..i].contains(&key) {
            return None;
        }
        keys[i] = key;
    }
    Some(keys)
}

/// Only the configured keys are probed, and only on focus changes.
#[cfg(windows)]
pub fn physically_down(key: KeyCode) -> bool {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetAsyncKeyState(key: i32) -> i16;
        fn MapVirtualKeyW(code: u32, kind: u32) -> u32;
    }
    let letter = |scan| unsafe { MapVirtualKeyW(scan, 3) as i32 };
    let code = match key {
        KeyA => letter(0x1e),
        KeyB => letter(0x30),
        KeyC => letter(0x2e),
        KeyD => letter(0x20),
        KeyE => letter(0x12),
        KeyF => letter(0x21),
        KeyG => letter(0x22),
        KeyH => letter(0x23),
        KeyI => letter(0x17),
        KeyJ => letter(0x24),
        KeyK => letter(0x25),
        KeyL => letter(0x26),
        KeyM => letter(0x32),
        KeyN => letter(0x31),
        KeyO => letter(0x18),
        KeyQ => letter(0x10),
        KeyR => letter(0x13),
        KeyS => letter(0x1f),
        KeyT => letter(0x14),
        KeyU => letter(0x16),
        KeyV => letter(0x2f),
        KeyW => letter(0x11),
        KeyX => letter(0x2d),
        KeyY => letter(0x15),
        KeyZ => letter(0x2c),
        Digit0 => letter(0xb),
        Digit3 => letter(0x4),
        Digit5 => letter(0x6),
        Digit6 => letter(0x7),
        Digit7 => letter(0x8),
        Digit8 => letter(0x9),
        Digit9 => letter(0xa),
        Numpad0 => 0x60,
        Numpad1 => 0x61,
        Numpad2 => 0x62,
        Numpad3 => 0x63,
        Numpad4 => 0x64,
        Numpad5 => 0x65,
        Numpad6 => 0x66,
        Numpad7 => 0x67,
        Numpad8 => 0x68,
        Numpad9 => 0x69,
        Space => 0x20,
        Enter => 0x0d,
        ArrowLeft => 0x25,
        ArrowUp => 0x26,
        ArrowRight => 0x27,
        ArrowDown => 0x28,
        ShiftLeft => 0xa0,
        ShiftRight => 0xa1,
        ControlLeft => 0xa2,
        ControlRight => 0xa3,
        Comma => letter(0x33),
        Period => letter(0x34),
        Slash => letter(0x35),
        Semicolon => letter(0x27),
        _ => return false,
    };
    unsafe { GetAsyncKeyState(code) < 0 }
}
#[cfg(not(windows))]
pub fn physically_down(_: KeyCode) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allowed_physical_keys_roundtrip_without_reserved_shortcuts() {
        let mut bound = defaults();
        for &(label, k) in CODES {
            assert_eq!(name(k), Some(label));
            if !DEFAULTS.contains(&k) {
                bound[0] = label.to_owned();
                assert_eq!(decode(&bound).unwrap()[0], k);
            }
        }
        bound[0] = bound[2].clone();
        assert!(decode(&bound).is_none());
        for k in [Escape, KeyP, F3, F4, F5, F11, Digit1, Digit2, Digit4] {
            assert!(name(k).is_none())
        }
    }
}
