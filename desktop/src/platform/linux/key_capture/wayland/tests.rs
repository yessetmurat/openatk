mod bare_compositor;
mod sway_bindings;
mod test_client;

use async_channel::Receiver;

use super::*;
use crate::model::KeyModifiers;
use crate::platform::KeyPress;
use bare_compositor::BareCompositor;
use sway_bindings::SwayBindings;
use test_client::{TestClient, TestWindow};

const CONTROL: u32 = 29;
const K: u32 = 37;
const L: u32 = 38;
const SUPER: u32 = 125;
const L_USAGE: u8 = 0x0f;

fn start_in(client: &TestClient, window: &TestWindow) -> (CaptureThread, Receiver<CaptureEvent>) {
    let (sender, events) = async_channel::unbounded();
    // SAFETY: both pointers are from the live client, and every test drops its capture before the
    // client, which it made first.
    let capture = unsafe { start(client.display(), window.surface(), sender) };

    (capture.unwrap(), events)
}

fn press_l(modifiers: KeyModifiers) -> CaptureEvent {
    CaptureEvent::Press(KeyPress {
        usage: Some(L_USAGE),
        modifiers,
    })
}

#[test]
#[ignore = "needs a Wayland compositor"]
fn a_shortcut_of_the_desktop_arrives_and_does_not_run() {
    let mut bindings = SwayBindings::watch();
    let mut client = TestClient::connect();
    let window = client.open_window();
    let (capture, events) = start_in(&client, &window);

    client.tap_with(SUPER, L);

    let system = KeyModifiers {
        system: true,
        ..KeyModifiers::default()
    };
    assert_eq!(events.recv_blocking(), Ok(press_l(system)));

    drop(capture);
    client.tap_with(SUPER, K);
    assert_eq!(bindings.next(), "nop k", "the first to run since the start");
    client.tap_with(SUPER, L);
    assert_eq!(bindings.next(), "nop l");
    assert!(events.recv_blocking().is_err(), "a drop sends nothing");
}

#[test]
#[ignore = "needs a Wayland compositor"]
fn a_capture_follows_another_at_once() {
    let mut client = TestClient::connect();
    let window = client.open_window();

    let (first, _) = start_in(&client, &window);
    drop(first);
    let (_second, events) = start_in(&client, &window);
    client.tap(L);

    assert_eq!(events.recv_blocking(), Ok(press_l(KeyModifiers::default())));
}

#[test]
#[ignore = "needs a Wayland compositor"]
fn a_modifier_held_before_the_capture_counts() {
    let mut client = TestClient::connect();
    let window = client.open_window();
    client.press(CONTROL);

    let (_capture, events) = start_in(&client, &window);
    client.tap(L);
    client.release(CONTROL);

    let control = KeyModifiers {
        control: true,
        ..KeyModifiers::default()
    };
    assert_eq!(events.recv_blocking(), Ok(press_l(control)));
}

#[test]
#[ignore = "needs a Wayland compositor"]
fn without_the_focus_the_capture_stays_open_and_forgets_held_keys() {
    let mut client = TestClient::connect();
    let window = client.open_window();
    let (_capture, events) = start_in(&client, &window);
    client.press(CONTROL);

    let mut other = TestClient::connect();
    let other_window = other.open_window();
    client.release(CONTROL);
    client.tap(K);
    other.close_window(other_window);
    client.wait_for_focus(&window);
    client.tap(L);

    assert_eq!(events.recv_blocking(), Ok(press_l(KeyModifiers::default())));
}

#[test]
fn a_compositor_that_lets_no_program_take_shortcuts_is_no_error() {
    let compositor = BareCompositor::start(&["wl_compositor", "wl_seat"]);
    let (sender, events) = async_channel::unbounded();

    // SAFETY: both pointers are from the live compositor connection, which outlives the capture.
    let capture = unsafe { start(compositor.display(), compositor.surface(), sender) };

    drop(capture.unwrap());
    assert!(events.recv_blocking().is_err(), "a drop sends nothing");
}
