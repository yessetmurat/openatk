//! What differs per operating system, behind types that name none.

mod key_press;
mod tray;
#[cfg(windows)]
mod windows;

pub use key_press::KeyPress;
pub use tray::{Tray, TrayEvent};
#[cfg(windows)]
pub use windows::{KeyCapture, LaunchAtLogin, claim_single_instance};

#[cfg(not(windows))]
compile_error!("the platform layer covers only Windows so far");
