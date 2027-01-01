//! The app's own settings, as the window shows and changes them.

use crate::model::{LoginItem, Preferences, strings};

/// What a failure is about, which decides when it is over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Concern {
    /// The tray icon could not be made or updated.
    TrayIcon,
    /// A capture of a key could not start.
    KeyCapture,
    /// One of these settings could not be changed.
    Change,
}

/// The app's own settings, and why something of the app itself failed. Kept apart from the mouse's
/// error, which also decides whether some of its settings can be written again.
pub struct AppSettings {
    preferences: Preferences,
    login_item: Box<dyn LoginItem>,
    has_tray_host: bool,
    /// The last failure that is not over, with its text.
    failure: Option<(Concern, String)>,
}

impl AppSettings {
    /// Joins the saved `preferences` and the system's `login_item`.
    #[must_use]
    pub fn new(preferences: Preferences, login_item: Box<dyn LoginItem>) -> Self {
        Self {
            preferences,
            login_item,
            has_tray_host: true,
            failure: None,
        }
    }

    /// Returns whether the user wants the tray icon.
    #[must_use]
    pub fn tray_icon(&self) -> bool {
        self.preferences.tray_icon()
    }

    /// Returns whether the app starts at login.
    #[must_use]
    pub fn launches_at_login(&self) -> bool {
        self.login_item.is_enabled()
    }

    /// Returns whether the desktop has a tray; it counts as there until told otherwise.
    #[must_use]
    pub fn has_tray_host(&self) -> bool {
        self.has_tray_host
    }

    /// Returns whether the tray icon is to be shown: the user wants it, and there is a tray.
    #[must_use]
    pub fn shows_tray_icon(&self) -> bool {
        self.tray_icon() && self.has_tray_host
    }

    /// Returns whether the choice of the tray icon has an effect now.
    #[must_use]
    pub fn can_change_tray_icon(&self) -> bool {
        self.has_tray_host
    }

    /// Returns whether launch at login can be changed. Without a tray the app runs only with its
    /// window, so launch at login can only be turned off.
    #[must_use]
    pub fn can_change_launch_at_login(&self) -> bool {
        self.has_tray_host || self.launches_at_login()
    }

    /// Returns why something failed. Any change of a setting that works clears it.
    #[must_use]
    pub fn error_text(&self) -> Option<&str> {
        self.failure.as_ref().map(|(_, text)| text.as_str())
    }

    /// Takes over why the tray icon could not be made or updated, or `None` once that worked.
    pub fn set_tray_failure(&mut self, text: Option<String>) {
        self.set_failure(Concern::TrayIcon, text);
    }

    /// Takes over why a capture of a key could not start, or `None` once one did.
    pub fn set_capture_failure(&mut self, text: Option<String>) {
        self.set_failure(Concern::KeyCapture, text);
    }

    /// Shows a failure, or clears it if it is the one shown: another one stays.
    fn set_failure(&mut self, concern: Concern, text: Option<String>) {
        if let Some(text) = text {
            self.failure = Some((concern, text));
        } else if matches!(&self.failure, Some((shown, _)) if *shown == concern) {
            self.failure = None;
        }
    }

    /// Takes over whether the desktop has a tray.
    pub fn set_has_tray_host(&mut self, has_tray_host: bool) {
        self.has_tray_host = has_tray_host;
    }

    /// Keeps whether the user wants the tray icon.
    pub fn set_tray_icon(&mut self, is_wanted: bool) {
        self.failure = self
            .preferences
            .set_tray_icon(is_wanted)
            .err()
            .map(|error| {
                (
                    Concern::Change,
                    strings::preferences_not_saved(&error.to_string()),
                )
            });
    }

    /// Turns launch at login on or off.
    pub fn set_launch_at_login(&mut self, is_enabled: bool) {
        self.failure = self.login_item.set_enabled(is_enabled).err().map(|error| {
            (
                Concern::Change,
                strings::launch_at_login_failed(&error.to_string()),
            )
        });
    }
}

#[cfg(test)]
mod tests;
