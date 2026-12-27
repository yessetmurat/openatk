//! Button actions, shortcuts and key capture.

use openatk_core::device::MouseCommand;
use openatk_core::settings::{
    Button, ButtonAction, DpiAction, MouseAction, ProfileAction, Shortcut, ShortcutKey, WheelAction,
};

use crate::model::key_usage::{self, ESCAPE, KeyModifiers, MAX_MODIFIERS};
use crate::model::{ButtonChange, ButtonRequest, MouseModel, strings};

const FIXED_ACTIONS: [ButtonAction; 11] = [
    ButtonAction::Mouse(MouseAction::Disabled),
    ButtonAction::Mouse(MouseAction::Left),
    ButtonAction::Mouse(MouseAction::Right),
    ButtonAction::Mouse(MouseAction::Middle),
    ButtonAction::Mouse(MouseAction::Side1),
    ButtonAction::Mouse(MouseAction::Side2),
    ButtonAction::Dpi(DpiAction::Cycle),
    ButtonAction::Dpi(DpiAction::Plus),
    ButtonAction::Dpi(DpiAction::Minus),
    ButtonAction::Wheel(WheelAction::Up),
    ButtonAction::Wheel(WheelAction::Down),
];

impl MouseModel {
    /// Returns the actions a button can be given: the fixed ones, one per profile of the mouse that
    /// a button can switch to, and a shortcut.
    #[must_use]
    pub fn action_choices(&self) -> Vec<ButtonAction> {
        let profile_count = self
            .snapshot
            .as_ref()
            .map_or(0, |snapshot| snapshot.profile_count)
            .min(ProfileAction::COUNT);

        let profiles =
            (0..profile_count).map(|index| ButtonAction::Profile(ProfileAction::Profile(index)));

        FIXED_ACTIONS
            .into_iter()
            .chain(profiles)
            .chain([
                ButtonAction::Profile(ProfileAction::Cycle),
                ButtonAction::Shortcut,
            ])
            .collect()
    }

    /// Returns the text of the button's stored shortcut, such as "Ctrl+C", or the unknown-shortcut
    /// label.
    #[must_use]
    pub fn shortcut_text(&self, button: Button) -> String {
        let keys = self.stored_shortcut(button).and_then(Shortcut::keys);

        match keys {
            Some(keys) if !keys.is_empty() => keys
                .into_iter()
                .map(key_usage::name)
                .collect::<Vec<_>>()
                .join("+"),
            _ => strings::UNKNOWN_SHORTCUT.to_owned(),
        }
    }

    /// Opens key capture on `button`, unless a write is in flight.
    pub fn begin_capture(&mut self, button: Button) {
        if self.is_pending {
            return;
        }

        self.capture_button = Some(button);
        self.capture_message = None;
    }

    /// Closes key capture.
    pub fn cancel_capture(&mut self) {
        self.capture_button = None;
        self.capture_message = None;
    }

    /// Takes a key press during capture: the key's HID `usage`, if it has one the mouse can send.
    /// Asks for the shortcut and closes the capture, or sets [`Self::capture_message`] and stays in
    /// capture when the key has no usage or too many modifiers are held. Escape closes the capture.
    pub fn capture_key(&mut self, usage: Option<u8>, modifiers: KeyModifiers) {
        let Some(button) = self.capture_button else {
            return;
        };

        if usage == Some(ESCAPE) {
            self.cancel_capture();
            return;
        }

        let Some(usage) = usage else {
            self.capture_message = Some(strings::UNMAPPED_KEY);
            return;
        };

        let mut keys = modifiers.keys();

        if keys.len() > MAX_MODIFIERS {
            self.capture_message = Some(strings::TOO_MANY_MODIFIERS);
            return;
        }

        keys.push(ShortcutKey::General(usage));

        if let Ok(shortcut) = Shortcut::from_keys(&keys) {
            self.request(button, ButtonChange::Shortcut(shortcut));
        }
    }

    /// Asks for a change to `button`. A change that would leave no left-click button is held in
    /// [`Self::confirmation`]; any other is sent. Closes key capture either way.
    pub fn request(&mut self, button: Button, change: ButtonChange) {
        self.cancel_capture();

        let Some(snapshot) = &self.snapshot else {
            return;
        };

        let request = ButtonRequest { button, change };

        if request.loses_primary_click(&snapshot.buttons) {
            self.confirmation = Some(request);
        } else {
            self.send_request(request);
        }
    }

    /// Sends the held request.
    pub fn confirm(&mut self) {
        if let Some(request) = self.confirmation.take() {
            self.send_request(request);
        }
    }

    /// Drops the held request.
    pub fn cancel_confirmation(&mut self) {
        self.confirmation = None;
    }

    /// Writes `request`, unless the mouse already holds it.
    fn send_request(&mut self, request: ButtonRequest) {
        let ButtonRequest { button, change } = request;
        let action = self.action(button);

        match change {
            ButtonChange::Action(chosen) => {
                if action.is_some_and(|action| action != chosen) && chosen.is_editable() {
                    self.write(MouseCommand::SetButton(button, chosen));
                }
            }
            ButtonChange::Shortcut(shortcut) => {
                let is_stored = action == Some(ButtonAction::Shortcut)
                    && self.stored_shortcut(button) == Some(&shortcut);

                if !is_stored {
                    self.write(MouseCommand::SetShortcut(button, shortcut));
                }
            }
        }
    }

    fn action(&self, button: Button) -> Option<ButtonAction> {
        self.snapshot
            .as_ref()?
            .buttons
            .iter()
            .find(|(other, _)| *other == button)
            .map(|&(_, action)| action)
    }

    fn stored_shortcut(&self, button: Button) -> Option<&Shortcut> {
        self.snapshot
            .as_ref()?
            .shortcuts
            .iter()
            .find(|(other, _)| *other == button)
            .map(|(_, shortcut)| shortcut)
    }
}
