//! The error line of the mouse model: its text and whether it is about connecting.

use openatk_core::device::MouseError;

/// A failure shown to the user.
pub(super) struct ShownError {
    pub(super) text: String,
    /// A failure to connect goes away once the mouse connects. Any other error stays until the
    /// next write, also across a lost connection and a new snapshot. A refusal counts as one
    /// about connecting even with a snapshot: a cable can be refused once before its node is
    /// ready, and then connect.
    is_about_connecting: bool,
}

impl ShownError {
    /// Describes `error`, which arrived while a snapshot was (`has_snapshot`) or was not shown.
    pub(super) fn new(error: &MouseError, has_snapshot: bool) -> Self {
        Self {
            text: error.to_string(),
            is_about_connecting: !has_snapshot || *error == MouseError::AccessDenied,
        }
    }

    /// Returns whether a snapshot makes this error obsolete.
    pub(super) fn is_about_connecting(&self) -> bool {
        self.is_about_connecting
    }
}
