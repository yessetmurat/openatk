//! The app's entry in the user's autostart folder, whose programs the desktop starts at login.

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::model::{LoginItem, strings};

/// The file of the app's entry.
const ENTRY: &str = "app.openatk.desktop";

/// Whether the desktop starts this copy of the app at login. The file holds the state.
#[derive(Debug)]
pub struct LaunchAtLogin {
    /// The autostart folder, or `None` when the system names none.
    folder: Option<PathBuf>,
    /// This program, or `None` when the system cannot tell. Looked up at the start, because the
    /// system gives no usable path any more once an update has replaced the file.
    program: Option<PathBuf>,
    argument: &'static str,
}

impl LaunchAtLogin {
    /// The entry of this program, which starts it with `argument`.
    #[must_use]
    pub fn new(argument: &'static str) -> Self {
        Self {
            folder: dirs::config_dir().map(|folder| folder.join("autostart")),
            program: env::current_exe().ok(),
            argument,
        }
    }

    /// Returns what the file has to hold.
    fn entry(&self) -> io::Result<String> {
        let program = self
            .program
            .as_deref()
            .and_then(Path::to_str)
            .ok_or_else(|| invalid_path(strings::LOGIN_PATH_UNKNOWN))?;

        if let Some(character) = program.chars().find(|&character| is_refused(character)) {
            // A line break or another control character is shown as its escape.
            let name = if character.is_ascii_control() {
                character.escape_default().to_string()
            } else {
                character.to_string()
            };

            return Err(invalid_path(&strings::login_path_refused(&name)));
        }

        Ok(format!(
            "[Desktop Entry]\nType=Application\nName={}\nExec=\"{program}\" {}\n",
            strings::APP_NAME,
            self.argument
        ))
    }
}

impl LoginItem for LaunchAtLogin {
    fn is_enabled(&self) -> bool {
        let stored = self
            .folder
            .as_deref()
            .and_then(|folder| fs::read_to_string(folder.join(ENTRY)).ok());

        matches!((stored, self.entry()), (Some(stored), Ok(entry)) if stored == entry)
    }

    fn set_enabled(&self, is_enabled: bool) -> io::Result<()> {
        if is_enabled {
            let entry = self.entry()?;
            let folder = self
                .folder
                .as_deref()
                .ok_or_else(|| invalid_path(strings::LOGIN_PATH_UNKNOWN))?;
            fs::create_dir_all(folder)?;

            return fs::write(folder.join(ENTRY), entry);
        }

        let Some(folder) = &self.folder else {
            return Ok(());
        };

        match fs::remove_file(folder.join(ENTRY)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }
}

/// The error for a program whose path cannot stand in the entry.
fn invalid_path(reason: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidFilename, reason)
}

/// Returns whether a desktop could fail to start a program with `character` in its path. Desktops
/// start the entry through GLib or through systemd. In a trial with GLib 2.74 and systemd 252 each
/// of these stopped at least one of them; the other ASCII characters and samples of other scripts
/// worked.
fn is_refused(character: char) -> bool {
    matches!(character, '%' | '"' | '\'' | '$' | '`' | '\\') || character.is_ascii_control()
}

#[cfg(test)]
mod tests;
