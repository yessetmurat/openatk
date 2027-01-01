//! The app's state: only what the mouse reported, plus whether a write is in flight.

mod buttons;
mod fields;
mod performance;
mod sensor;
mod shown_error;

use openatk_core::device::{MouseCommand, MouseEvent, MouseSnapshot};
use openatk_core::settings::Button;

use crate::model::field_draft::FieldDraft;
use crate::model::mouse_model::shown_error::ShownError;
use crate::model::{ButtonRequest, CommandSink, MenuTarget};

/// The app's state. Every value shown comes from the snapshot, so a pick is not shown before the
/// mouse confirms it.
pub struct MouseModel {
    snapshot: Option<MouseSnapshot>,
    is_pending: bool,
    error: Option<ShownError>,
    confirmation: Option<ButtonRequest>,
    capture_button: Option<Button>,
    capture_message: Option<&'static str>,
    /// Text typed into a numeric field and not yet written. There is only one: an edit in another
    /// field commits this one first, so no typed text is replaced unseen.
    draft: Option<FieldDraft>,
    sink: Box<dyn CommandSink>,
}

impl MouseModel {
    /// Creates a model with no mouse, which sends through `sink`.
    #[must_use]
    pub fn new(sink: Box<dyn CommandSink>) -> Self {
        Self {
            snapshot: None,
            is_pending: false,
            error: None,
            confirmation: None,
            capture_button: None,
            capture_message: None,
            draft: None,
            sink,
        }
    }

    /// Returns the settings as read from the mouse, or `None` when no mouse can be reached.
    #[must_use]
    pub fn snapshot(&self) -> Option<&MouseSnapshot> {
        self.snapshot.as_ref()
    }

    /// Returns why the last write or background operation failed.
    #[must_use]
    pub fn error_text(&self) -> Option<&str> {
        self.error.as_ref().map(|error| error.text.as_str())
    }

    /// Returns the change held until the user confirms it.
    #[must_use]
    pub fn confirmation(&self) -> Option<&ButtonRequest> {
        self.confirmation.as_ref()
    }

    /// Returns the button whose shortcut key is being captured.
    #[must_use]
    pub fn capture_button(&self) -> Option<Button> {
        self.capture_button
    }

    /// Returns why the last captured key was refused.
    #[must_use]
    pub fn capture_message(&self) -> Option<&'static str> {
        self.capture_message
    }

    /// Applies an event from the mouse.
    pub fn apply(&mut self, event: MouseEvent) {
        match event {
            MouseEvent::NotConnected => {
                self.snapshot = None;
                self.is_pending = false;
                self.draft = None;
                self.cancel_capture();
                self.confirmation = None;
            }
            MouseEvent::Snapshot(snapshot) => {
                if self
                    .error
                    .as_ref()
                    .is_some_and(ShownError::is_about_connecting)
                {
                    self.error = None;
                }

                self.snapshot = Some(snapshot);
                self.is_pending = false;
                self.draft = None;
            }
            MouseEvent::Battery(battery) => {
                if let Some(snapshot) = &mut self.snapshot {
                    snapshot.battery = battery;
                }
            }
            MouseEvent::CommandFailed(error) => {
                self.error = Some(ShownError::new(&error, self.snapshot.is_some()));
                self.is_pending = false;
                self.draft = None;
            }
        }
    }

    /// Reads everything again, unless a write is in flight: its snapshot is on the way.
    pub fn refresh(&self) {
        if !self.is_pending {
            self.sink.send(MouseCommand::Refresh);
        }
    }

    /// Turns background polling on or off. No event follows it, so it never marks a write pending,
    /// and it goes out even while one is.
    pub fn set_background_polling(&self, is_enabled: bool) {
        self.sink
            .send(MouseCommand::SetBackgroundPolling(is_enabled));
    }

    /// Asks for what a menu item selects. The menu keeps showing the snapshot until the mouse
    /// answers.
    pub fn pick(&mut self, target: MenuTarget) {
        match target {
            MenuTarget::Stage(index) => self.select_stage(index),
            MenuTarget::Rate(rate) => self.select_polling(rate),
            MenuTarget::Profile(index) => self.select_profile(index),
        }
    }

    /// Sends a write, unless one is in flight. It clears the error and any typed text, and stays
    /// pending until its result arrives.
    fn write(&mut self, command: MouseCommand) {
        if self.is_pending {
            return;
        }

        self.error = None;
        self.is_pending = true;
        self.draft = None;
        self.cancel_capture();
        self.confirmation = None;

        self.sink.send(command);
    }
}

#[cfg(test)]
mod tests;
