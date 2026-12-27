//! One running copy of the app per Windows session, told by a named event that also carries the
//! word from a second start.
#![allow(unsafe_code, reason = "the event is a Win32 object")]

use std::thread;

use windows::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, WAIT_OBJECT_0,
};
use windows::Win32::System::Threading::{CreateEventW, INFINITE, SetEvent, WaitForSingleObject};
use windows::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};
use windows::core::HSTRING;

/// Becomes the running copy named `name`, which calls `on_open` whenever a later start asks for
/// its window. Returns `false` when another copy runs already; that copy is asked for its window if
/// `wants_window`. When the system cannot tell, the app runs without the check.
#[must_use]
pub fn claim_single_instance(
    name: &str,
    wants_window: bool,
    on_open: impl Fn() + Send + 'static,
) -> bool {
    // `Local` keeps the event to this user's session.
    let name = HSTRING::from(format!("Local\\{name}"));

    // SAFETY: the name lives through the call and no security attributes are passed. The last
    // error is read right after the call, on the same thread.
    let (event, last_error) = unsafe { (CreateEventW(None, false, false, &name), GetLastError()) };

    match event {
        Ok(event) if last_error == ERROR_ALREADY_EXISTS => {
            if wants_window {
                ask_for_window(event);
            }

            false
        }
        Ok(event) => {
            wait_for_requests(event, on_open);

            true
        }
        // A copy that runs as administrator holds it.
        Err(error) => error.code() != ERROR_ACCESS_DENIED.to_hresult(),
    }
}

/// Asks the running copy for its window and lets it take the foreground from this process.
fn ask_for_window(event: HANDLE) {
    // SAFETY: the event is open; both calls only fail when the system refuses them, and then the
    // running copy stays as it is.
    unsafe {
        let _ = AllowSetForegroundWindow(ASFW_ANY);
        let _ = SetEvent(event);
    }
}

/// Calls `on_open` on a thread of its own each time the event is set. The thread and the event last
/// as long as the program.
fn wait_for_requests(event: HANDLE, on_open: impl Fn() + Send + 'static) {
    // A handle does not cross threads, its number does.
    let event = event.0 as isize;

    thread::spawn(move || {
        // SAFETY: the event is never closed.
        while unsafe { WaitForSingleObject(HANDLE(event as _), INFINITE) } == WAIT_OBJECT_0 {
            on_open();
        }
    });
}

#[cfg(test)]
mod tests;
