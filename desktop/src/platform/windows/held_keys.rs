//! Which keys the capture took from the system, and the presses they make.

use std::collections::HashSet;

use crate::model::KeyModifiers;
use crate::platform::KeyPress;
use crate::platform::main_block::Modifier;
use crate::platform::windows::scan_code::ScanCode;

/// What a key event does while a capture is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Outcome {
    /// The system gets the event: its key was held before the capture opened.
    Pass,
    /// Nobody gets the event.
    Take,
    /// Nobody gets the event, and it is a key press.
    Press(KeyPress),
}

/// The keys held while a capture is open.
#[derive(Debug, Default)]
pub(super) struct HeldKeys {
    /// The keys pressed since the capture opened.
    keys: HashSet<ScanCode>,
    /// The modifiers that were held already. They count for a press, but stay the system's.
    earlier_modifiers: HashSet<ScanCode>,
}

impl HeldKeys {
    /// Starts with the modifiers that are held as the capture opens.
    pub(super) fn new(earlier_modifiers: impl IntoIterator<Item = ScanCode>) -> Self {
        Self {
            keys: HashSet::new(),
            earlier_modifiers: earlier_modifiers.into_iter().collect(),
        }
    }

    /// Handles a key going down. `was_down` is whether the system already saw it held, so that
    /// this is an auto-repeat of a press before the capture.
    pub(super) fn key_down(&mut self, code: ScanCode, was_down: bool) -> Outcome {
        if was_down {
            return Outcome::Pass;
        }

        let is_repeat = !self.keys.insert(code);
        let is_modifier = code.modifier().is_some() || code == ScanCode::ALT_GR_CONTROL;

        if is_repeat || is_modifier {
            return Outcome::Take;
        }

        Outcome::Press(KeyPress {
            usage: code.usage(),
            modifiers: self.modifiers(),
        })
    }

    /// Handles a key going up. The system must see the end of a press it saw begin.
    pub(super) fn key_up(&mut self, code: ScanCode) -> Outcome {
        self.earlier_modifiers.remove(&code);

        if self.keys.remove(&code) {
            Outcome::Take
        } else {
            Outcome::Pass
        }
    }

    fn modifiers(&self) -> KeyModifiers {
        let holds = |modifier| {
            self.keys
                .union(&self.earlier_modifiers)
                .any(|key| key.modifier() == Some(modifier))
        };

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
