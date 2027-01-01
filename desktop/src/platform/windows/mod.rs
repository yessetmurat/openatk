//! The Windows pieces.

mod held_keys;
mod key_capture;
mod launch_at_login;
mod program_icon;
mod scan_code;
mod single_instance;
mod tray_host;

pub use key_capture::KeyCapture;
pub use launch_at_login::LaunchAtLogin;
pub use program_icon::program_icon;
pub use single_instance::claim_single_instance;
pub use tray_host::watch_tray_host;
