//! Takes the keyboard on X11: a grab on an own connection, which goes to every key before any
//! program or the window manager does.

use std::error::Error;
use std::io;
use std::os::fd::AsFd;

use async_channel::Sender;
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xkb::{ConnectionExt as _, ID, PerClientFlag};
use x11rb::protocol::xproto::{
    ChangeWindowAttributesAux, ConnectionExt as _, EventMask, GrabMode, GrabStatus, InputFocus,
    Keycode, NotifyMode, Window,
};
use x11rb::rust_connection::RustConnection;

use crate::model::strings;
use crate::platform::CaptureEvent;
use crate::platform::linux::held_keys::HeldKeys;
use crate::platform::linux::key_capture::capture_thread::{CaptureThread, StopSignal, Wake};
use crate::platform::linux::key_code::KeyCode;

type Failure = Box<dyn Error + Send + Sync>;

/// Why a capture is over.
#[derive(Debug, PartialEq, Eq)]
enum End {
    Stopped,
    FocusLost,
}

/// Grabs the keyboard for `window`, which has to have the focus, until the returned thread is
/// dropped or another window gets the focus.
///
/// # Errors
/// When another program holds the keyboard, the window is without the focus, or the X server
/// cannot be reached.
pub(super) fn start(window: Window, events: Sender<CaptureEvent>) -> io::Result<CaptureThread> {
    let (connection, mut held) = grab(window).map_err(io::Error::other)?;

    CaptureThread::spawn(move |stop| {
        let end = read(&connection, &mut held, &events, stop);

        // The keyboard is free before anyone hears of the end. This fails only when the connection
        // is gone, and then the server has freed the keyboard.
        let _ = ungrab(&connection);

        if !matches!(end, Ok(End::Stopped)) {
            // This fails only when the capture is closing.
            let _ = events.try_send(CaptureEvent::Ended);
        }
    })
}

/// Connects and grabs the keyboard. Returns the keys already held as well.
fn grab(window: Window) -> Result<(RustConnection, HeldKeys), Failure> {
    let (connection, _) = x11rb::connect(None)?;

    // Without this the auto-repeat of a key looks like more presses of it.
    connection.xkb_use_extension(1, 0)?.reply()?;
    connection
        .xkb_per_client_flags(
            ID::USE_CORE_KBD.into(),
            PerClientFlag::DETECTABLE_AUTO_REPEAT,
            PerClientFlag::DETECTABLE_AUTO_REPEAT,
            0_u32.into(),
            0_u32.into(),
            0_u32.into(),
        )?
        .reply()?;

    // The mask counts for this connection alone.
    let attributes = ChangeWindowAttributesAux::new().event_mask(EventMask::FOCUS_CHANGE);
    connection
        .change_window_attributes(window, &attributes)?
        .check()?;

    let grab = connection
        .grab_keyboard(
            false,
            window,
            x11rb::CURRENT_TIME,
            GrabMode::ASYNC,
            GrabMode::ASYNC,
        )?
        .reply()?;

    match grab.status {
        GrabStatus::SUCCESS => {}
        GrabStatus::NOT_VIEWABLE => return Err(strings::WINDOW_NOT_IN_FRONT.into()),
        // Another program has grabbed or frozen it. The one status left, a wrong time, does not
        // come back for the current time.
        _ => return Err(strings::KEYBOARD_IN_USE.into()),
    }

    // No event tells of a focus that had left before the mask was set.
    if !has_focus(&connection, window)? {
        ungrab(&connection)?;
        return Err(strings::WINDOW_NOT_IN_FRONT.into());
    }

    let key_bits = connection.query_keymap()?.reply()?.keys;
    let held = (0..=Keycode::MAX)
        .filter(|&key| key_bits[usize::from(key / 8)] & (1 << (key % 8)) != 0)
        .map(key_code);

    Ok((connection, HeldKeys::new(held)))
}

/// Gives the keyboard back. It is free when this returns, because the server has answered.
fn ungrab(connection: &RustConnection) -> Result<(), Failure> {
    Ok(connection.ungrab_keyboard(x11rb::CURRENT_TIME)?.check()?)
}

/// Returns whether the keys go to `window`. The toolkit gives it no child windows, which could have
/// the focus instead. Without a window manager, and with some of them, the focus belongs to no
/// window: the keys go to the one under the pointer, where the user has just clicked.
fn has_focus(connection: &RustConnection, window: Window) -> Result<bool, Failure> {
    let focus = connection.get_input_focus()?.reply()?.focus;

    Ok(focus == window || focus == Window::from(InputFocus::POINTER_ROOT))
}

/// Sends the key presses until the capture is over.
fn read(
    connection: &RustConnection,
    held: &mut HeldKeys,
    events: &Sender<CaptureEvent>,
    stop: &StopSignal,
) -> Result<End, Failure> {
    loop {
        // Before the wait, because events also arrive together with the replies read earlier.
        while let Some(event) = connection.poll_for_event()? {
            match event {
                Event::KeyPress(event) => held.key_down(key_code(event.detail)),
                Event::KeyRelease(event) => {
                    if let Some(press) = held.key_up(key_code(event.detail)) {
                        // This fails only when the capture is closing.
                        let _ = events.try_send(CaptureEvent::Press(press));
                    }
                }
                Event::FocusOut(event) if is_focus_lost(event.mode) => return Ok(End::FocusLost),
                _ => {}
            }
        }

        if stop.wait(connection.stream().as_fd())? == Wake::Stop {
            return Ok(End::Stopped);
        }
    }
}

/// Returns whether a window that got a `FocusOut` lost the focus to another one. The grab itself
/// sends one too.
fn is_focus_lost(mode: NotifyMode) -> bool {
    matches!(mode, NotifyMode::NORMAL | NotifyMode::WHILE_GRABBED)
}

/// Returns the position of a key. X11 counts from 8, the first number it allows.
fn key_code(key: Keycode) -> KeyCode {
    KeyCode(u32::from(key).saturating_sub(8))
}

#[cfg(test)]
mod tests;
