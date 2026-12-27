//! The Windows pieces.

mod held_keys;
mod key_capture;
mod launch_at_login;
mod scan_code;
mod single_instance;

pub use key_capture::KeyCapture;
pub use launch_at_login::LaunchAtLogin;
pub use single_instance::claim_single_instance;
