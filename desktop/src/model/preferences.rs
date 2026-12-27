//! The app's own settings, kept in a file. Nothing here is stored on the mouse.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// What the file holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Stored {
    tray_icon: bool,
}

impl Default for Stored {
    fn default() -> Self {
        Self { tray_icon: true }
    }
}

/// The app's own settings.
#[derive(Debug)]
pub struct Preferences {
    stored: Stored,
    path: PathBuf,
}

impl Preferences {
    /// Returns where the settings are kept: the user's folder for them, or the current folder when the
    /// system names none.
    #[must_use]
    pub fn default_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_default()
            .join("openatk")
            .join("preferences.json")
    }

    /// Reads the settings from the file at `path`. A missing or damaged file gives the defaults: the
    /// tray icon is on until the user turns it off.
    #[must_use]
    pub fn load(path: &Path) -> Self {
        let stored = fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();

        Self {
            stored,
            path: path.to_owned(),
        }
    }

    /// Returns whether the tray icon is shown, which also keeps the app alive without its window.
    #[must_use]
    pub fn tray_icon(&self) -> bool {
        self.stored.tray_icon
    }

    /// Shows or hides the tray icon from now on. The choice holds for this run even when it cannot
    /// be saved.
    ///
    /// # Errors
    /// The system's error when the file cannot be written.
    pub fn set_tray_icon(&mut self, is_shown: bool) -> io::Result<()> {
        self.stored.tray_icon = is_shown;

        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)?;
        }

        fs::write(&self.path, serde_json::to_vec(&self.stored)?)
    }
}

#[cfg(test)]
mod tests;
