//! The system's list of programs to start at sign-in.

use std::io;

/// The app's entry in the system's list of programs to start at sign-in, so tests can stand in for
/// the system's. The system holds the state.
pub trait LoginItem {
    /// Returns whether the system starts this copy of the app.
    fn is_enabled(&self) -> bool;

    /// Adds or removes the entry.
    ///
    /// # Errors
    /// The system's error when the entry cannot be changed.
    fn set_enabled(&self, is_enabled: bool) -> io::Result<()>;
}
