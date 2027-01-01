//! The main block of the keyboard, where a key has the same number in a set 1 scan code and in an
//! evdev code: up to 88, the F12 key.

/// A modifier key, left or right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Modifier {
    Control,
    Shift,
    Alt,
    System,
}

/// Returns the modifier with the number `code`, or `None` when the main block has none there.
pub(super) fn modifier(code: u32) -> Option<Modifier> {
    match code {
        0x1d => Some(Modifier::Control),
        0x2a | 0x36 => Some(Modifier::Shift),
        0x38 => Some(Modifier::Alt),
        _ => None,
    }
}

/// Returns the HID usage of the key with the number `code`, or `None` when the main block has no
/// key there that the mouse can send.
pub(super) fn usage(code: u32) -> Option<u8> {
    let usage = match code {
        0x01 => 0x29,
        0x02..=0x0b => 0x1e + offset(code, 0x02),
        0x0c => 0x2d,
        0x0d => 0x2e,
        0x0e => 0x2a,
        0x0f => 0x2b,
        0x10..=0x19 => letter(b"QWERTYUIOP"[usize::from(offset(code, 0x10))]),
        0x1a => 0x2f,
        0x1b => 0x30,
        0x1c => 0x28,
        0x1e..=0x26 => letter(b"ASDFGHJKL"[usize::from(offset(code, 0x1e))]),
        0x27 => 0x33,
        0x28 => 0x34,
        0x29 => 0x35,
        0x2b => 0x31,
        0x2c..=0x32 => letter(b"ZXCVBNM"[usize::from(offset(code, 0x2c))]),
        0x33 => 0x36,
        0x34 => 0x37,
        0x35 => 0x38,
        0x39 => 0x2c,
        0x3b..=0x44 => 0x3a + offset(code, 0x3b),
        0x57 => 0x44,
        0x58 => 0x45,
        _ => return None,
    };

    Some(usage)
}

/// Returns how far `code` is from `first`, in a range of one row of keys.
fn offset(code: u32, first: u32) -> u8 {
    u8::try_from(code - first).expect("a row holds at most ten keys")
}

/// Returns the usage of a capital letter.
fn letter(letter: u8) -> u8 {
    0x04 + letter - b'A'
}

#[cfg(test)]
mod tests;
