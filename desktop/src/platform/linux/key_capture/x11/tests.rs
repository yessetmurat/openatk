use std::iter;
use std::thread;

use async_channel::Receiver;
use x11rb::protocol::sync::{
    ConnectionExt as _, Int64, TESTTYPE, Trigger, VALUETYPE, Waitcondition,
};
use x11rb::protocol::xproto::{
    CreateWindowAux, InputFocus, KEY_PRESS_EVENT, KEY_RELEASE_EVENT, ModMask, WindowClass,
};
use x11rb::protocol::xtest::ConnectionExt as _;

use super::*;
use crate::model::KeyModifiers;
use crate::platform::KeyPress;

const CONTROL: u8 = 29;
const A: u8 = 30;
const L: u8 = 38;
const SUPER: u8 = 125;
const A_USAGE: u8 = 0x04;
const L_USAGE: u8 = 0x0f;

/// A program with two windows, the first of which has the focus, and a user at the keyboard.
struct Desk {
    connection: RustConnection,
    windows: [Window; 2],
}

impl Desk {
    fn open() -> Self {
        let (connection, screen) = x11rb::connect(None).unwrap();
        let root = connection.setup().roots[screen].root;
        let windows = [0, 100].map(|x| open_window(&connection, root, x));

        let desk = Self {
            connection,
            windows,
        };
        desk.focus(0);

        desk
    }

    fn focus(&self, index: usize) {
        self.set_focus(self.windows[index]);
    }

    fn set_focus(&self, focus: Window) {
        self.connection
            .set_input_focus(InputFocus::PARENT, focus, x11rb::CURRENT_TIME)
            .unwrap()
            .check()
            .unwrap();
    }

    fn start(&self) -> (CaptureThread, Receiver<CaptureEvent>) {
        let (sender, events) = async_channel::unbounded();
        let capture = start(self.windows[0], sender).unwrap();

        (capture, events)
    }

    /// Asks for the keyboard as another program.
    fn grab(&self) -> GrabStatus {
        self.connection
            .grab_keyboard(
                false,
                self.windows[1],
                x11rb::CURRENT_TIME,
                GrabMode::ASYNC,
                GrabMode::ASYNC,
            )
            .unwrap()
            .reply()
            .unwrap()
            .status
    }

    fn press(&self, key: u8) {
        self.send(KEY_PRESS_EVENT, key);
    }

    fn release(&self, key: u8) {
        self.send(KEY_RELEASE_EVENT, key);
    }

    fn tap(&self, key: u8) {
        self.press(key);
        self.release(key);
    }

    /// Returns once the server has repeated the key held since now, by the server's own clock.
    fn wait_for_repeats(&self) {
        let connection = &self.connection;
        let keyboard = ID::USE_CORE_KBD.into();
        connection.xkb_use_extension(1, 0).unwrap().reply().unwrap();
        connection.sync_initialize(3, 1).unwrap().reply().unwrap();
        let controls = connection.xkb_get_controls(keyboard).unwrap();
        let controls = controls.reply().unwrap();
        let counters = connection.sync_list_system_counters().unwrap();
        let counters = counters.reply().unwrap().counters;
        let clock = counters
            .iter()
            .find(|counter| counter.name == b"SERVERTIME")
            .unwrap();

        let time = Int64 {
            hi: 0,
            lo: u32::from(controls.repeat_delay + 2 * controls.repeat_interval),
        };
        let trigger = Trigger {
            counter: clock.counter,
            wait_type: VALUETYPE::RELATIVE,
            wait_value: time,
            test_type: TESTTYPE::POSITIVE_COMPARISON,
        };
        let condition = Waitcondition {
            trigger,
            event_threshold: Int64 { hi: 0, lo: 0 },
        };

        // The server answers nothing on this connection before the time has come.
        connection
            .sync_await_(&[condition])
            .unwrap()
            .check()
            .unwrap();
    }

    fn send(&self, event: u8, key: u8) {
        self.connection
            .xtest_fake_input(event, key + 8, x11rb::CURRENT_TIME, x11rb::NONE, 0, 0, 0)
            .unwrap()
            .check()
            .unwrap();
    }
}

/// Another program, such as a window manager, that waits for Super with a key.
struct DesktopShortcut(RustConnection);

impl DesktopShortcut {
    fn bind(key: u8) -> Self {
        let (connection, screen) = x11rb::connect(None).unwrap();
        let root = connection.setup().roots[screen].root;
        let (modifier, mode) = (ModMask::M4, GrabMode::ASYNC);
        connection
            .grab_key(false, root, modifier, key + 8, mode, mode)
            .unwrap()
            .check()
            .unwrap();

        Self(connection)
    }

    /// Returns whether the shortcut was pressed since the last look.
    fn has_run(&self) -> bool {
        // Whatever was sent before the answer has arrived with it.
        self.0.get_input_focus().unwrap().reply().unwrap();

        // The first key of another keyboard also tells every program about that keyboard.
        iter::from_fn(|| self.0.poll_for_event().unwrap())
            .filter(|event| matches!(event, Event::KeyPress(_)))
            .count()
            > 0
    }
}

fn open_window(connection: &RustConnection, root: Window, x: i16) -> Window {
    let window = connection.generate_id().unwrap();
    // No window manager decides when the window shows and what has the focus.
    let options = CreateWindowAux::new().override_redirect(1);

    connection
        .create_window(
            x11rb::COPY_DEPTH_FROM_PARENT,
            window,
            root,
            x,
            0,
            100,
            100,
            0,
            WindowClass::INPUT_OUTPUT,
            x11rb::COPY_FROM_PARENT,
            &options,
        )
        .unwrap();
    connection.map_window(window).unwrap().check().unwrap();

    window
}

fn press(usage: u8, modifiers: KeyModifiers) -> CaptureEvent {
    CaptureEvent::Press(KeyPress {
        usage: Some(usage),
        modifiers,
    })
}

#[test]
#[ignore = "needs an X server"]
fn a_shortcut_arrives_with_its_modifier() {
    let desk = Desk::open();
    let (_capture, events) = desk.start();

    desk.press(SUPER);
    desk.tap(L);
    desk.release(SUPER);

    let system = KeyModifiers {
        system: true,
        ..KeyModifiers::default()
    };
    assert_eq!(events.recv_blocking(), Ok(press(L_USAGE, system)));
}

#[test]
#[ignore = "needs an X server"]
fn a_modifier_held_before_the_capture_counts() {
    let desk = Desk::open();
    desk.press(CONTROL);

    let (_capture, events) = desk.start();
    desk.tap(L);
    desk.release(CONTROL);

    let control = KeyModifiers {
        control: true,
        ..KeyModifiers::default()
    };
    assert_eq!(events.recv_blocking(), Ok(press(L_USAGE, control)));
}

#[test]
#[ignore = "needs an X server"]
fn a_held_key_that_repeats_makes_one_press() {
    let desk = Desk::open();
    let (_capture, events) = desk.start();

    desk.press(A);
    desk.wait_for_repeats();
    desk.release(A);
    desk.tap(L);

    let none = KeyModifiers::default();
    assert_eq!(events.recv_blocking(), Ok(press(A_USAGE, none)));
    assert_eq!(events.recv_blocking(), Ok(press(L_USAGE, none)));
}

#[test]
#[ignore = "needs an X server"]
fn a_combination_held_through_its_capture_does_not_reach_the_desktop() {
    let desk = Desk::open();
    let shortcuts = DesktopShortcut::bind(L);
    let (capture, events) = desk.start();
    // As the app does, which closes the capture with the first press.
    let app = thread::spawn(move || {
        let event = events.recv_blocking();
        drop(capture);

        event
    });

    desk.press(SUPER);
    desk.press(L);
    desk.wait_for_repeats();
    desk.release(L);
    let event = app.join().unwrap();
    desk.release(SUPER);

    let system = KeyModifiers {
        system: true,
        ..KeyModifiers::default()
    };
    assert_eq!(event, Ok(press(L_USAGE, system)));
    assert!(!shortcuts.has_run());

    desk.press(SUPER);
    desk.tap(L);
    desk.release(SUPER);
    assert!(shortcuts.has_run(), "it runs without a capture");
}

#[test]
#[ignore = "needs an X server"]
fn the_focus_in_another_window_ends_the_capture_and_the_grab_does_not() {
    let desk = Desk::open();
    let (_capture, events) = desk.start();

    desk.tap(L);
    let none = KeyModifiers::default();
    assert_eq!(events.recv_blocking(), Ok(press(L_USAGE, none)));

    desk.focus(1);
    assert_eq!(events.recv_blocking(), Ok(CaptureEvent::Ended));
    assert_eq!(desk.grab(), GrabStatus::SUCCESS, "the keyboard is free");
}

#[test]
#[ignore = "needs an X server"]
fn another_program_gets_the_keyboard_only_after_the_drop() {
    let desk = Desk::open();
    let (capture, events) = desk.start();
    assert_eq!(desk.grab(), GrabStatus::ALREADY_GRABBED);

    drop(capture);

    assert_eq!(desk.grab(), GrabStatus::SUCCESS);
    assert!(events.recv_blocking().is_err(), "a drop sends nothing");
}

#[test]
#[ignore = "needs an X server"]
fn the_keyboard_is_not_taken_from_another_window() {
    let desk = Desk::open();
    desk.focus(1);
    let (sender, _events) = async_channel::unbounded();

    let error = start(desk.windows[0], sender).unwrap_err();

    assert_eq!(error.to_string(), strings::WINDOW_NOT_IN_FRONT);
    assert_eq!(desk.grab(), GrabStatus::SUCCESS, "the keyboard is free");
}

#[test]
#[ignore = "needs an X server"]
fn a_hidden_window_gets_no_keyboard() {
    let desk = Desk::open();
    let hidden = desk.connection.unmap_window(desk.windows[0]).unwrap();
    hidden.check().unwrap();
    let (sender, _events) = async_channel::unbounded();

    let error = start(desk.windows[0], sender).unwrap_err();

    assert_eq!(error.to_string(), strings::WINDOW_NOT_IN_FRONT);
}

#[test]
#[ignore = "needs an X server"]
fn a_focus_that_follows_the_pointer_is_enough() {
    let desk = Desk::open();
    desk.set_focus(InputFocus::POINTER_ROOT.into());

    let (_capture, events) = desk.start();
    desk.tap(L);

    let none = KeyModifiers::default();
    assert_eq!(events.recv_blocking(), Ok(press(L_USAGE, none)));
}

#[test]
#[ignore = "needs an X server"]
fn a_keyboard_held_by_another_program_is_an_error() {
    let desk = Desk::open();
    assert_eq!(desk.grab(), GrabStatus::SUCCESS);
    let (sender, _events) = async_channel::unbounded();

    let error = start(desk.windows[0], sender).unwrap_err();

    assert_eq!(error.to_string(), strings::KEYBOARD_IN_USE);
}
