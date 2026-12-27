//! The app's own settings, as the window shows and changes them.

use crate::model::{LoginItem, Preferences, strings};

/// The app's own settings, and why the last change of one failed. Kept apart from the mouse's
/// error, which also decides whether some of its settings can be written again.
pub struct AppSettings {
    preferences: Preferences,
    login_item: Box<dyn LoginItem>,
    error_text: Option<String>,
}

impl AppSettings {
    /// Joins the saved `preferences` and the system's `login_item`.
    #[must_use]
    pub fn new(preferences: Preferences, login_item: Box<dyn LoginItem>) -> Self {
        Self {
            preferences,
            login_item,
            error_text: None,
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

    /// Returns why the last change failed.
    #[must_use]
    pub fn error_text(&self) -> Option<&str> {
        self.error_text.as_deref()
    }

    /// Shows `text` as the reason of a failure, until the next change.
    pub fn report(&mut self, text: String) {
        self.error_text = Some(text);
    }

    /// Keeps whether the user wants the tray icon.
    pub fn set_tray_icon(&mut self, is_wanted: bool) {
        self.error_text = self
            .preferences
            .set_tray_icon(is_wanted)
            .err()
            .map(|error| strings::preferences_not_saved(&error.to_string()));
    }

    /// Turns launch at login on or off.
    pub fn set_launch_at_login(&mut self, is_enabled: bool) {
        self.error_text = self
            .login_item
            .set_enabled(is_enabled)
            .err()
            .map(|error| strings::launch_at_login_failed(&error.to_string()));
    }
}

#[cfg(test)]
mod tests;
