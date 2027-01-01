//! Takes every key press from the system while a capture is open.

mod capture_thread;
mod wayland;
mod x11;

use std::io;

use async_channel::Sender;
use gpui_kit::Window;
use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};

use crate::platform::CaptureEvent;
use crate::platform::linux::key_capture::capture_thread::CaptureThread;

/// An open capture: every key goes to it, shortcuts of the desktop included, until this is dropped.
/// It belongs to the content of its window, and must not outlive the app's run.
#[derive(Debug)]
pub struct KeyCapture {
    _thread: CaptureThread,
}

impl KeyCapture {
    /// Whether the owner has to end the capture when its window is no longer in front. Here the
    /// capture itself sees when the keyboard goes to another window.
    pub const ENDS_WHEN_INACTIVE: bool = false;

    /// Opens a capture for `window`, which has the focus, that sends what happens to `events`.
    ///
    /// # Errors
    /// The system's error when it refuses the keyboard, and [`io::ErrorKind::Unsupported`] for a
    /// window of an unknown display system.
    #[allow(
        unsafe_code,
        reason = "the connection and the window are foreign pointers"
    )]
    pub fn start(window: &Window, events: Sender<CaptureEvent>) -> io::Result<Self> {
        let handles = HasWindowHandle::window_handle(window)
            .and_then(|surface| Ok((surface.as_raw(), window.display_handle()?.as_raw())))
            .map_err(|_| io::ErrorKind::Unsupported)?;

        let thread = match handles {
            (RawWindowHandle::Xcb(window), _) => x11::start(window.window.get(), events),
            (RawWindowHandle::Wayland(window), RawDisplayHandle::Wayland(display)) => {
                // SAFETY: both pointers come from a window that is borrowed here, so they are live.
                // The toolkit keeps its display until its run ends, and the capture ends before:
                // its owner is part of the content of the window, which the toolkit drops when the
                // window closes, and at the latest as it quits, before it lets go of the display.
                // A panic on the interface thread is outside of this: the toolkit then drops its
                // display before its windows, and the reader can touch a display that is gone while
                // the program ends.
                unsafe { wayland::start(display.display, window.surface, events) }
            }
            _ => Err(io::ErrorKind::Unsupported.into()),
        };

        Ok(Self { _thread: thread? })
    }
}
