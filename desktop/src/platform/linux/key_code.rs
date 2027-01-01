//! Physical keys as the kernel reports them.

use crate::platform::main_block;
use crate::platform::main_block::Modifier;

/// A key's position on the keyboard: its evdev code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct KeyCode(pub(super) u32);

impl KeyCode {
    /// Returns the modifier at this position.
    pub(super) fn modifier(self) -> Option<Modifier> {
        match self.0 {
            97 => Some(Modifier::Control),
            100 => Some(Modifier::Alt),
            125 | 126 => Some(Modifier::System),
            code => main_block::modifier(code),
        }
    }

    /// Returns the HID usage of the key at this position, or `None` for a key the mouse cannot
    /// send.
    pub(super) fn usage(self) -> Option<u8> {
        let usage = match self.0 {
            102 => 0x4a,
            103 => 0x52,
            104 => 0x4b,
            105 => 0x50,
            106 => 0x4f,
            107 => 0x4d,
            108 => 0x51,
            109 => 0x4e,
            111 => 0x4c,
            code => return main_block::usage(code),
        };

        Some(usage)
    }
}

#[cfg(test)]
mod tests;
