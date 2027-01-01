//! Takes the keyboard on Wayland: reads it beside the toolkit, on the same connection, and asks the
//! compositor to leave its own shortcuts to the window.
#![allow(
    unsafe_code,
    reason = "the connection and the window are foreign pointers"
)]

use std::error::Error;
use std::ffi::c_void;
use std::io;
use std::ptr::NonNull;

use async_channel::Sender;
use wayland_client::backend::{Backend, ObjectId, WaylandError};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_keyboard;
use wayland_client::protocol::wl_keyboard::{KeyState, WlKeyboard};
use wayland_client::protocol::wl_registry;
use wayland_client::protocol::wl_registry::WlRegistry;
use wayland_client::protocol::wl_seat;
use wayland_client::protocol::wl_seat::{Capability, WlSeat};
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, WEnum, delegate_noop};
use wayland_protocols::wp::keyboard_shortcuts_inhibit::zv1::client::{
    zwp_keyboard_shortcuts_inhibit_manager_v1, zwp_keyboard_shortcuts_inhibitor_v1,
};
use zwp_keyboard_shortcuts_inhibit_manager_v1::ZwpKeyboardShortcutsInhibitManagerV1;
use zwp_keyboard_shortcuts_inhibitor_v1::ZwpKeyboardShortcutsInhibitorV1;

use crate::platform::CaptureEvent;
use crate::platform::linux::held_keys::HeldKeys;
use crate::platform::linux::key_capture::capture_thread::{CaptureThread, StopSignal, Wake};
use crate::platform::linux::key_code::KeyCode;

type Failure = Box<dyn Error + Send + Sync>;

/// Reads the keyboard until the returned thread is dropped, with the shortcuts of the compositor
/// off for `surface`. Keys arrive only while this app has the focus, so the capture stays open
/// without it.
///
/// # Errors
/// When the compositor has no seat or the connection is broken.
///
/// # Safety
/// `display` is a live `wl_display` and `surface` a live `wl_surface` of it. The surface may go
/// after the call; the display has to stay until the returned thread is dropped.
pub(super) unsafe fn start(
    display: NonNull<c_void>,
    surface: NonNull<c_void>,
    events: Sender<CaptureEvent>,
) -> io::Result<CaptureThread> {
    // SAFETY: the caller keeps the display until the thread is dropped, and the drop waits for the
    // thread, which owns everything that uses this connection. The connection does not close a
    // display that it was given.
    let backend = unsafe { Backend::from_foreign_display(display.as_ptr().cast()) };
    let connection = Connection::from_backend(backend);

    // SAFETY: the caller keeps the surface through this call, and nothing keeps the id after it.
    let surface = unsafe { ObjectId::from_ptr(WlSurface::interface(), surface.as_ptr().cast()) };
    let surface = surface
        .and_then(|id| WlSurface::from_id(&connection, id))
        .map_err(io::Error::other)?;

    let (mut queue, mut reader) = open(connection, &surface, events).map_err(io::Error::other)?;

    CaptureThread::spawn(move |stop| {
        if read(&mut queue, &mut reader, stop).is_err() {
            // This fails only when the capture is closing.
            let _ = reader.events.try_send(CaptureEvent::Ended);
        }
    })
}

/// Takes the keyboard. When this returns, the compositor sends every later key to the reader too.
fn open(
    connection: Connection,
    surface: &WlSurface,
    events: Sender<CaptureEvent>,
) -> Result<(EventQueue<KeyReader>, KeyReader), Failure> {
    let (globals, mut queue) = registry_queue_init::<KeyReader>(&connection)?;
    let handle = queue.handle();

    // Version 5 is the first in which a client can give a seat back.
    let seat: WlSeat = globals.bind(&handle, 5..=9, ())?;
    // Without this protocol only the shortcuts that the desktop keeps do not arrive.
    let inhibition = globals
        .bind::<ZwpKeyboardShortcutsInhibitManagerV1, _, _>(&handle, 1..=1, ())
        .ok()
        .map(|manager| {
            let inhibitor = manager.inhibit_shortcuts(surface, &seat, &handle, ());

            (manager, inhibitor)
        });
    let mut reader = KeyReader {
        connection,
        seat,
        inhibition,
        keyboard: None,
        held: HeldKeys::default(),
        events,
    };

    // The answer tells whether the seat has a keyboard, and the handler then asks for it.
    queue.roundtrip(&mut reader)?;
    reader.flush()?;

    Ok((queue, reader))
}

/// Handles the events of the keyboard until the capture is dropped.
fn read(
    queue: &mut EventQueue<KeyReader>,
    reader: &mut KeyReader,
    stop: &StopSignal,
) -> Result<(), Failure> {
    loop {
        queue.dispatch_pending(reader)?;
        reader.flush()?;

        // There is no guard while the queue holds events, which are then handled first.
        let Some(guard) = queue.prepare_read() else {
            continue;
        };

        if stop.wait(guard.connection_fd())? == Wake::Stop {
            return Ok(());
        }

        unless_blocked(guard.read().map(|_| ()))?;
    }
}

/// Passes over an operation that could not go on: the toolkit shares the socket, and it can read or
/// fill it first.
fn unless_blocked(result: Result<(), WaylandError>) -> Result<(), WaylandError> {
    match result {
        Err(WaylandError::Io(error)) if error.kind() == io::ErrorKind::WouldBlock => Ok(()),
        result => result,
    }
}

/// The objects of one capture and the keys held in it. The drop gives the objects back to the
/// compositor: a window can have only one inhibitor, and the connection lives on.
struct KeyReader {
    connection: Connection,
    seat: WlSeat,
    inhibition: Option<(
        ZwpKeyboardShortcutsInhibitManagerV1,
        ZwpKeyboardShortcutsInhibitorV1,
    )>,
    /// There while the seat has a keyboard.
    keyboard: Option<WlKeyboard>,
    held: HeldKeys,
    events: Sender<CaptureEvent>,
}

impl KeyReader {
    fn flush(&self) -> Result<(), WaylandError> {
        unless_blocked(self.connection.flush())
    }

    fn release_keyboard(&mut self) {
        if let Some(keyboard) = self.keyboard.take() {
            keyboard.release();
        }
    }
}

impl Drop for KeyReader {
    fn drop(&mut self) {
        if let Some((manager, inhibitor)) = &self.inhibition {
            inhibitor.destroy();
            manager.destroy();
        }

        self.release_keyboard();
        self.seat.release();
        // This fails only when the connection is broken, and then the compositor has freed all.
        let _ = self.flush();
    }
}

impl Dispatch<WlSeat, ()> for KeyReader {
    fn event(
        reader: &mut Self,
        seat: &WlSeat,
        event: wl_seat::Event,
        _: &(),
        _: &Connection,
        handle: &QueueHandle<Self>,
    ) {
        let wl_seat::Event::Capabilities {
            capabilities: WEnum::Value(capabilities),
        } = event
        else {
            return;
        };

        // To ask a seat for a keyboard that it does not have breaks the connection.
        if !capabilities.contains(Capability::Keyboard) {
            reader.release_keyboard();
        } else if reader.keyboard.is_none() {
            reader.keyboard = Some(seat.get_keyboard(handle, ()));
        }
    }
}

impl Dispatch<WlKeyboard, ()> for KeyReader {
    fn event(
        reader: &mut Self,
        _: &WlKeyboard,
        event: wl_keyboard::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            wl_keyboard::Event::Enter { keys, .. } => {
                let (codes, _) = keys.as_chunks();
                let held = codes.iter().map(|&code| KeyCode(u32::from_ne_bytes(code)));

                reader.held = HeldKeys::new(held);
            }
            // Releases do not arrive from now on.
            wl_keyboard::Event::Leave { .. } => reader.held.clear(),
            wl_keyboard::Event::Key {
                key,
                state: WEnum::Value(KeyState::Pressed),
                ..
            } => reader.held.key_down(KeyCode(key)),
            wl_keyboard::Event::Key {
                key,
                state: WEnum::Value(KeyState::Released),
                ..
            } => {
                if let Some(press) = reader.held.key_up(KeyCode(key)) {
                    // This fails only when the capture is closing.
                    let _ = reader.events.try_send(CaptureEvent::Press(press));
                }
            }
            _ => {}
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for KeyReader {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(KeyReader: ignore ZwpKeyboardShortcutsInhibitManagerV1);
delegate_noop!(KeyReader: ignore ZwpKeyboardShortcutsInhibitorV1);

#[cfg(test)]
mod tests;
