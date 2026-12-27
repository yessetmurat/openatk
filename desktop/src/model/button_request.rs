//! A change to one button that the user asked for.

use openatk_core::settings::{Button, ButtonAction, MouseAction, Shortcut};

const LEFT_CLICK: ButtonAction = ButtonAction::Mouse(MouseAction::Left);

/// What a button should become.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ButtonChange {
    /// An action other than a shortcut.
    Action(ButtonAction),
    /// A keyboard shortcut.
    Shortcut(Shortcut),
}

/// A change to one button that the user asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ButtonRequest {
    /// The button to change.
    pub button: Button,
    /// What it should become.
    pub change: ButtonChange,
}

impl ButtonRequest {
    /// Returns whether the change leaves none of `buttons` clicking as the left button, when one
    /// did before.
    #[must_use]
    pub fn loses_primary_click(&self, buttons: &[(Button, ButtonAction)]) -> bool {
        let clicks_now = buttons.contains(&(self.button, LEFT_CLICK));
        let clicks_after = self.change == ButtonChange::Action(LEFT_CLICK);
        let another_clicks = buttons
            .iter()
            .any(|&(button, action)| button != self.button && action == LEFT_CLICK);

        clicks_now && !clicks_after && !another_clicks
    }
}

#[cfg(test)]
mod tests;
