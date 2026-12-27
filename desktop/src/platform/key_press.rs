//! A key press taken during capture.

use crate::model::KeyModifiers;

/// A press of a key other than a modifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyPress {
    /// The key's HID usage, or `None` for a key the mouse cannot send.
    pub usage: Option<u8>,
    /// The modifiers held with it.
    pub modifiers: KeyModifiers,
}
