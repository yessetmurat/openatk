//! Physical keys as Windows reports them.

/// A key's position on the keyboard: its set 1 scan code, with 0xE000 added for an extended key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct ScanCode(pub(super) u32);

/// A modifier key, left or right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Modifier {
    Control,
    Shift,
    Alt,
    System,
}

impl ScanCode {
    /// The Ctrl press that Windows adds before the right Alt key of layouts with AltGr.
    pub(super) const ALT_GR_CONTROL: Self = Self(0x21d);

    /// Returns the modifier at this position.
    pub(super) fn modifier(self) -> Option<Modifier> {
        match self.0 {
            0x1d | 0xe01d => Some(Modifier::Control),
            0x2a | 0x36 => Some(Modifier::Shift),
            0x38 | 0xe038 => Some(Modifier::Alt),
            0xe05b | 0xe05c => Some(Modifier::System),
            _ => None,
        }
    }

    /// Returns the HID usage of the key at this position, or `None` for a key the mouse cannot
    /// send.
    pub(super) fn usage(self) -> Option<u8> {
        let usage = match self.0 {
            0x01 => 0x29,
            0x02..=0x0b => 0x1e + offset(self.0, 0x02),
            0x0c => 0x2d,
            0x0d => 0x2e,
            0x0e => 0x2a,
            0x0f => 0x2b,
            0x10..=0x19 => letter(b"QWERTYUIOP"[usize::from(offset(self.0, 0x10))]),
            0x1a => 0x2f,
            0x1b => 0x30,
            0x1c => 0x28,
            0x1e..=0x26 => letter(b"ASDFGHJKL"[usize::from(offset(self.0, 0x1e))]),
            0x27 => 0x33,
            0x28 => 0x34,
            0x29 => 0x35,
            0x2b => 0x31,
            0x2c..=0x32 => letter(b"ZXCVBNM"[usize::from(offset(self.0, 0x2c))]),
            0x33 => 0x36,
            0x34 => 0x37,
            0x35 => 0x38,
            0x39 => 0x2c,
            0x3b..=0x44 => 0x3a + offset(self.0, 0x3b),
            0x57 => 0x44,
            0x58 => 0x45,
            0xe047 => 0x4a,
            0xe049 => 0x4b,
            0xe053 => 0x4c,
            0xe04f => 0x4d,
            0xe051 => 0x4e,
            0xe04d => 0x4f,
            0xe04b => 0x50,
            0xe050 => 0x51,
            0xe048 => 0x52,
            _ => return None,
        };

        Some(usage)
    }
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
