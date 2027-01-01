//! Physical keys as Windows reports them.

use crate::platform::main_block;
use crate::platform::main_block::Modifier;

/// A key's position on the keyboard: its set 1 scan code, with 0xE000 added for an extended key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct ScanCode(pub(super) u32);

impl ScanCode {
    /// The Ctrl press that Windows adds before the right Alt key of layouts with AltGr.
    pub(super) const ALT_GR_CONTROL: Self = Self(0x21d);

    /// Returns the modifier at this position.
    pub(super) fn modifier(self) -> Option<Modifier> {
        match self.0 {
            0xe01d => Some(Modifier::Control),
            0xe038 => Some(Modifier::Alt),
            0xe05b | 0xe05c => Some(Modifier::System),
            code => main_block::modifier(code),
        }
    }

    /// Returns the HID usage of the key at this position, or `None` for a key the mouse cannot
    /// send.
    pub(super) fn usage(self) -> Option<u8> {
        let usage = match self.0 {
            0xe047 => 0x4a,
            0xe049 => 0x4b,
            0xe053 => 0x4c,
            0xe04f => 0x4d,
            0xe051 => 0x4e,
            0xe04d => 0x4f,
            0xe04b => 0x50,
            0xe050 => 0x51,
            0xe048 => 0x52,
            code => return main_block::usage(code),
        };

        Some(usage)
    }
}

#[cfg(test)]
mod tests;
