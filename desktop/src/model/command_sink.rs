//! Where the model sends its commands.

use openatk_core::device::{MouseCommand, MouseService};

/// Takes commands for the mouse, so tests can stand in for the service.
pub trait CommandSink {
    /// Queues `command`. Its outcome arrives as events.
    fn send(&self, command: MouseCommand);
}

impl CommandSink for MouseService {
    fn send(&self, command: MouseCommand) {
        MouseService::send(self, command);
    }
}
