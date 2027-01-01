//! What differs per operating system, behind types that name none.

mod key_press;
#[cfg(target_os = "linux")]
mod linux;
mod main_block;
mod tray;
#[cfg(windows)]
mod windows;

pub use key_press::{CaptureEvent, KeyPress};
#[cfg(target_os = "linux")]
pub use linux::{KeyCapture, LaunchAtLogin, claim_single_instance, program_icon, watch_tray_host};
pub use tray::{Tray, TrayEvent};
#[cfg(windows)]
pub use windows::{
    KeyCapture, LaunchAtLogin, claim_single_instance, program_icon, watch_tray_host,
};

/// Whether the user can change the size of the window.
pub const HAS_RESIZABLE_WINDOW: bool = cfg!(target_os = "linux");

#[cfg(not(any(windows, target_os = "linux")))]
compile_error!("the platform layer covers only Windows and Linux");
