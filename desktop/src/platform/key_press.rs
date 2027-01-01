//! What a capture of the keyboard reports.

use crate::model::KeyModifiers;

/// A press of a key other than a modifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyPress {
    /// The key's HID usage, or `None` for a key the mouse cannot send.
    pub usage: Option<u8>,
    /// The modifiers held with it.
    pub modifiers: KeyModifiers,
}

/// What happens in an open capture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureEvent {
    /// The user pressed a key. Linux tells it when the key goes up, Windows when it goes down.
    Press(KeyPress),
    /// The capture ended by itself and holds the keyboard no longer. Nothing follows it.
    Ended,
}
