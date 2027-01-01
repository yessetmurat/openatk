//! Takes every key press from the system while a capture is open.
//!
//! A hook, because the window never sees combinations with the Windows key: the shell takes them
//! first.
#![allow(unsafe_code, reason = "the hook is a Win32 object")]

use std::cell::RefCell;
use std::io;

use async_channel::Sender;
use gpui_kit::Window;
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VIRTUAL_KEY, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_RCONTROL,
    VK_RMENU, VK_RSHIFT, VK_RWIN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, HC_ACTION, HHOOK, KBDLLHOOKSTRUCT, LLKHF_EXTENDED, LLKHF_UP, SetWindowsHookExW,
    UnhookWindowsHookEx, WH_KEYBOARD_LL,
};

use crate::platform::CaptureEvent;
use crate::platform::windows::held_keys::{HeldKeys, Outcome};
use crate::platform::windows::scan_code::ScanCode;

const EXTENDED_PREFIX: u32 = 0xe000;

/// The modifier keys, with their positions.
const MODIFIERS: [(VIRTUAL_KEY, ScanCode); 8] = [
    (VK_LCONTROL, ScanCode(0x1d)),
    (VK_RCONTROL, ScanCode(0xe01d)),
    (VK_LSHIFT, ScanCode(0x2a)),
    (VK_RSHIFT, ScanCode(0x36)),
    (VK_LMENU, ScanCode(0x38)),
    (VK_RMENU, ScanCode(0xe038)),
    (VK_LWIN, ScanCode(0xe05b)),
    (VK_RWIN, ScanCode(0xe05c)),
];

thread_local! {
    /// What the hook procedure needs; the system calls it on the thread that set the hook.
    static CAPTURE: RefCell<Option<Capture>> = const { RefCell::new(None) };
}

struct Capture {
    keys: HeldKeys,
    events: Sender<CaptureEvent>,
}

/// An open capture: the system and every app get no keys until this is dropped. It belongs to a
/// thread that handles window messages.
#[derive(Debug)]
pub struct KeyCapture {
    hook: HHOOK,
}

impl KeyCapture {
    /// The hook takes the keys of every app, so the capture must not outlast the time its window is
    /// in front.
    pub const ENDS_WHEN_INACTIVE: bool = true;

    /// Opens a capture that sends key presses to `events`. The hook belongs to no window.
    ///
    /// # Errors
    /// The system's error when it refuses the hook.
    pub fn start(_window: &Window, events: Sender<CaptureEvent>) -> io::Result<Self> {
        // SAFETY: a null module name asks for this program's handle, and the procedure has the
        // signature of a keyboard hook and lives as long as the program.
        let hook = unsafe {
            let module = GetModuleHandleW(None)?;

            SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_procedure), Some(module.into()), 0)?
        };

        CAPTURE.set(Some(Capture {
            keys: HeldKeys::new(held_modifiers()),
            events,
        }));

        Ok(Self { hook })
    }
}

impl Drop for KeyCapture {
    fn drop(&mut self) {
        CAPTURE.take();

        // SAFETY: the hook was set in `start` and is removed once, here. A failure means that the
        // system already removed it.
        let _ = unsafe { UnhookWindowsHookEx(self.hook) };
    }
}

extern "system" fn hook_procedure(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // SAFETY: with this code `lparam` points to the event, which lives through the call.
        let event = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };

        if takes(event) {
            return LRESULT(1);
        }
    }

    // SAFETY: passes on the arguments the system gave this procedure.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// Handles `event` and returns whether the capture takes it from the system.
fn takes(event: &KBDLLHOOKSTRUCT) -> bool {
    let is_extended = event.flags.contains(LLKHF_EXTENDED);
    let is_up = event.flags.contains(LLKHF_UP);
    let code = position(event.vkCode, event.scanCode, is_extended);

    CAPTURE.with_borrow_mut(|capture| {
        let Some(capture) = capture else {
            return false;
        };

        let outcome = if is_up {
            capture.keys.key_up(code)
        } else {
            capture.keys.key_down(code, is_down(event.vkCode))
        };

        if let Outcome::Press(press) = outcome {
            // This fails only when the capture is closing.
            let _ = capture.events.try_send(CaptureEvent::Press(press));
        }

        outcome != Outcome::Pass
    })
}

/// Returns the position of the key of an event. A modifier is known by its virtual key, because
/// programs that send keys, such as the ones that remap a keyboard, can leave out its scan code.
fn position(virtual_key: u32, scan_code: u32, is_extended: bool) -> ScanCode {
    let prefix = if is_extended { EXTENDED_PREFIX } else { 0 };
    let reported = ScanCode(scan_code | prefix);

    if reported == ScanCode::ALT_GR_CONTROL {
        return reported;
    }

    MODIFIERS
        .into_iter()
        .find(|(key, _)| u32::from(key.0) == virtual_key)
        .map_or(reported, |(_, code)| code)
}

/// Returns the modifiers that are held now.
fn held_modifiers() -> impl Iterator<Item = ScanCode> {
    MODIFIERS
        .into_iter()
        .filter(|(key, _)| is_down(key.0.into()))
        .map(|(_, code)| code)
}

/// Returns whether the system holds this virtual key as down. In a hook this is the state before
/// the event.
fn is_down(virtual_key: u32) -> bool {
    let Ok(virtual_key) = i32::try_from(virtual_key) else {
        return false;
    };

    // SAFETY: the call takes any number and only reads the state of the keyboard. The top bit,
    // which is the sign, tells that the key is down.
    unsafe { GetAsyncKeyState(virtual_key) < 0 }
}

#[cfg(test)]
mod tests;
