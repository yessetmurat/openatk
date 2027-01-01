//! Which keys are held during a capture, and the presses they make.

use std::collections::HashSet;

use crate::model::KeyModifiers;
use crate::platform::KeyPress;
use crate::platform::linux::key_code::KeyCode;
use crate::platform::main_block::Modifier;

/// The keys held while a capture is open.
///
/// A press counts only when its key is released. It ends the capture, and the auto-repeat of a key
/// that is still down would then go to the desktop, which takes it for its own shortcut.
#[derive(Debug, Default)]
pub(super) struct HeldKeys {
    keys: HashSet<KeyCode>,
    /// The newest key that is down, with the press it makes.
    press: Option<(KeyCode, KeyPress)>,
}

impl HeldKeys {
    /// Starts with the keys that are held as the capture opens.
    pub(super) fn new(held: impl IntoIterator<Item = KeyCode>) -> Self {
        Self {
            keys: held.into_iter().collect(),
            press: None,
        }
    }

    /// Handles a key going down. The press counts when the key goes up.
    pub(super) fn key_down(&mut self, code: KeyCode) {
        let is_repeat = !self.keys.insert(code);

        // A modifier makes no press of its own, and neither does the auto-repeat of a held key.
        if is_repeat || code.modifier().is_some() {
            return;
        }

        let press = KeyPress {
            usage: code.usage(),
            modifiers: self.modifiers(),
        };
        self.press = Some((code, press));
    }

    /// Handles a key going up. Returns its press, unless a newer one replaced it.
    pub(super) fn key_up(&mut self, code: KeyCode) -> Option<KeyPress> {
        self.keys.remove(&code);

        self.press
            .take_if(|(pressed, _)| *pressed == code)
            .map(|(_, press)| press)
    }

    /// Forgets every held key, and the press of one.
    pub(super) fn clear(&mut self) {
        *self = Self::default();
    }

    fn modifiers(&self) -> KeyModifiers {
        let holds = |modifier| self.keys.iter().any(|key| key.modifier() == Some(modifier));

        KeyModifiers {
            control: holds(Modifier::Control),
            shift: holds(Modifier::Shift),
            alt: holds(Modifier::Alt),
            system: holds(Modifier::System),
        }
    }
}

#[cfg(test)]
mod tests;
