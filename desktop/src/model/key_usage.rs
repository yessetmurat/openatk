//! The HID usages the mouse stores for keys, and their names.

use openatk_core::settings::ShortcutKey;

/// The HID usage of the Escape key.
pub(super) const ESCAPE: u8 = 0x29;

/// The most modifiers a shortcut can hold.
pub(super) const MAX_MODIFIERS: usize = 2;

/// The modifier keys held during a key press.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KeyModifiers {
    /// A Ctrl key.
    pub control: bool,
    /// A Shift key.
    pub shift: bool,
    /// An Alt key.
    pub alt: bool,
    /// A Windows, Super or Command key.
    pub system: bool,
}

impl KeyModifiers {
    /// Returns the held modifiers as shortcut keys, in the order of their HID masks.
    #[must_use]
    pub fn keys(self) -> Vec<ShortcutKey> {
        [
            (self.control, 1),
            (self.shift, 2),
            (self.alt, 4),
            (self.system, 8),
        ]
        .into_iter()
        .filter(|&(is_held, _)| is_held)
        .map(|(_, mask)| ShortcutKey::Modifier(mask))
        .collect()
    }
}

/// Returns the name of `key`. Labels follow US key positions; the usage is the same on every
/// layout.
#[must_use]
pub(super) fn name(key: ShortcutKey) -> String {
    match key {
        ShortcutKey::Modifier(mask) => modifier_name(mask),
        ShortcutKey::General(usage) => {
            general_name(usage).unwrap_or_else(|| format!("Key {usage:#x}"))
        }
    }
}

fn modifier_name(mask: u8) -> String {
    let name = match mask {
        1 => "Ctrl",
        2 => "Shift",
        4 => "Alt",
        8 if cfg!(target_os = "macos") => "Cmd",
        8 if cfg!(target_os = "linux") => "Super",
        8 => "Win",
        _ => return format!("Modifier {mask:#x}"),
    };

    name.to_owned()
}

/// Returns the name of a general key, or `None` when it has none.
#[must_use]
fn general_name(usage: u8) -> Option<String> {
    let name = match usage {
        0x04..=0x1d => return Some(char::from(b'A' + usage - 0x04).to_string()),
        0x1e..=0x26 => return Some(char::from(b'1' + usage - 0x1e).to_string()),
        0x27 => "0",
        0x28 => "Enter",
        ESCAPE => "Esc",
        0x2a => "Backspace",
        0x2b => "Tab",
        0x2c => "Space",
        0x2d => "-",
        0x2e => "=",
        0x2f => "[",
        0x30 => "]",
        0x31 => "\\",
        0x33 => ";",
        0x34 => "'",
        0x35 => "`",
        0x36 => ",",
        0x37 => ".",
        0x38 => "/",
        0x3a..=0x45 => return Some(format!("F{}", usage - 0x39)),
        0x4a => "Home",
        0x4b => "Page Up",
        0x4c => "Delete",
        0x4d => "End",
        0x4e => "Page Down",
        0x4f => "Right",
        0x50 => "Left",
        0x51 => "Down",
        0x52 => "Up",
        _ => return None,
    };

    Some(name.to_owned())
}

#[cfg(test)]
mod tests;
