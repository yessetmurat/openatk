//! The app's entry in the user's `Run` key, whose programs Windows starts at sign-in.

use std::env;
use std::io;

use windows_registry::CURRENT_USER;

use crate::model::LoginItem;

/// The user's list of programs that start at sign-in.
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

/// The name of the app's entry.
const ENTRY: &str = "openatk";

/// Whether the system starts this copy of the app at sign-in. The system holds the state.
///
/// shortcut: an entry switched off in Task Manager still counts as on, read `StartupApproved` when
/// that matters.
#[derive(Debug)]
pub struct LaunchAtLogin {
    key: String,
    argument: &'static str,
}

impl LaunchAtLogin {
    /// The entry of this program, which starts it with `argument`.
    #[must_use]
    pub fn new(argument: &'static str) -> Self {
        Self {
            key: RUN_KEY.to_owned(),
            argument,
        }
    }

    fn command(&self) -> io::Result<String> {
        let program = env::current_exe()?;

        Ok(format!("\"{}\" {}", program.display(), self.argument))
    }
}

impl LoginItem for LaunchAtLogin {
    fn is_enabled(&self) -> bool {
        let stored = CURRENT_USER
            .open(&self.key)
            .and_then(|key| key.get_string(ENTRY));

        matches!((stored, self.command()), (Ok(stored), Ok(command)) if stored == command)
    }

    fn set_enabled(&self, is_enabled: bool) -> io::Result<()> {
        let key = CURRENT_USER.create(&self.key)?;

        if is_enabled {
            key.set_string(ENTRY, self.command()?)?;
        } else if key.get_value(ENTRY).is_ok() {
            key.remove_value(ENTRY)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests;
