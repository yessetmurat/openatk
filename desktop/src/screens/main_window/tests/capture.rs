//! The window while a button waits for its shortcut key.

use std::cell::{Cell, RefCell};
use std::io;
use std::rc::{Rc, Weak};

use async_channel::Sender;
use gpui_kit::{FocusHandle, VisualTestContext};
use openatk_core::settings::{Shortcut, ShortcutKey};

use super::*;
use crate::model::KeyModifiers;
use crate::platform::{CaptureEvent, KeyPress};

const BUTTON: Button = Button::Middle;
const C: u8 = 0x06;

/// Stands in for the system's keyboard.
#[derive(Clone, Default)]
pub(super) struct FakeKeyboard {
    /// Where the last capture sends its events, for as long as the capture is open.
    capture: Rc<RefCell<Weak<Sender<CaptureEvent>>>>,
    refuses: Rc<Cell<bool>>,
}

impl FakeKeyboard {
    /// Returns what the window opens its captures with.
    pub(super) fn opener(&self) -> TakeKeyboard {
        let keyboard = self.clone();

        Rc::new(move |_, events| {
            if keyboard.refuses.get() {
                return Err(io::ErrorKind::ResourceBusy.into());
            }

            let capture = Rc::new(events);
            *keyboard.capture.borrow_mut() = Rc::downgrade(&capture);

            Ok(Box::new(capture))
        })
    }

    fn is_taken(&self) -> bool {
        self.capture.borrow().strong_count() > 0
    }

    /// Returns where the open capture sends its events.
    fn events(&self) -> Rc<Sender<CaptureEvent>> {
        let capture = self.capture.borrow().upgrade();

        capture.expect("a capture is open")
    }

    fn send(&self, event: CaptureEvent, cx: &mut TestAppContext) {
        self.events().try_send(event).expect("the window listens");
        cx.run_until_parked();
    }
}

impl Fixture {
    /// Opens the buttons of the mouse, with a capture for one of them.
    fn open_capture(cx: &mut TestAppContext) -> Self {
        let mut snapshot = sample_snapshot();
        snapshot.buttons = vec![
            (Button::Left, ButtonAction::Mouse(MouseAction::Left)),
            (BUTTON, ButtonAction::Mouse(MouseAction::Middle)),
        ];
        let fixture = Self::open(Some(snapshot), cx);

        fixture.act(cx, |window, cx| window.click(strings::BUTTONS, cx));
        fixture.begin_capture(cx);
        assert!(fixture.keyboard.is_taken());

        fixture
    }

    fn begin_capture(&self, cx: &mut TestAppContext) {
        self.model.update(cx, |model, cx| {
            model.begin_capture(BUTTON);
            cx.notify();
        });
        cx.run_until_parked();
    }

    fn captures(&self, cx: &TestAppContext) -> bool {
        self.model
            .read_with(cx, |model, _| model.capture_button().is_some())
    }

    fn focus(&self, cx: &mut TestAppContext) -> Option<FocusHandle> {
        cx.update_window(self.window, |_, window, cx| window.focused(cx))
            .unwrap()
    }
}

#[gpui_kit::test]
fn a_key_pressed_in_a_capture_becomes_the_shortcut(cx: &mut TestAppContext) {
    let fixture = Fixture::open_capture(cx);

    fixture.keyboard.send(
        CaptureEvent::Press(KeyPress {
            usage: Some(C),
            modifiers: KeyModifiers::default(),
        }),
        cx,
    );

    let shortcut = Shortcut::from_keys(&[ShortcutKey::General(C)]).unwrap();
    assert_eq!(
        fixture.writes(),
        [MouseCommand::SetShortcut(BUTTON, shortcut)]
    );
    assert!(!fixture.keyboard.is_taken());
}

#[gpui_kit::test]
fn tab_moves_the_focus_only_without_a_capture(cx: &mut TestAppContext) {
    let fixture = Fixture::open_capture(cx);
    let before = fixture.focus(cx);

    fixture.act(cx, |window, cx| window.press("tab", cx));
    assert_eq!(fixture.focus(cx), before);

    fixture.keyboard.send(CaptureEvent::Ended, cx);
    fixture.act(cx, |window, cx| window.press("tab", cx));
    assert_ne!(fixture.focus(cx), before);
}

#[gpui_kit::test]
fn a_capture_that_ends_by_itself_asks_for_no_key_any_more(cx: &mut TestAppContext) {
    let fixture = Fixture::open_capture(cx);

    fixture.keyboard.send(CaptureEvent::Ended, cx);

    assert!(!fixture.captures(cx));
    assert!(!fixture.keyboard.is_taken());
}

#[gpui_kit::test]
fn a_capture_that_fails_without_a_word_asks_for_no_key_any_more(cx: &mut TestAppContext) {
    let fixture = Fixture::open_capture(cx);

    fixture.keyboard.events().close();
    cx.run_until_parked();

    assert!(!fixture.captures(cx));
    assert!(!fixture.keyboard.is_taken());
}

#[gpui_kit::test]
fn a_capture_that_starts_clears_the_error_of_a_refused_one(cx: &mut TestAppContext) {
    let fixture = Fixture::open_capture(cx);
    let has_error = |cx: &TestAppContext| {
        fixture
            .settings
            .read_with(cx, |settings, _| settings.error_text().is_some())
    };
    fixture.keyboard.send(CaptureEvent::Ended, cx);

    fixture.keyboard.refuses.set(true);
    fixture.begin_capture(cx);
    assert!(!fixture.captures(cx));
    assert!(has_error(cx));

    fixture.keyboard.refuses.set(false);
    fixture.begin_capture(cx);
    assert!(fixture.captures(cx));
    assert!(!has_error(cx));
}

#[gpui_kit::test]
fn leaving_the_section_frees_the_keyboard(cx: &mut TestAppContext) {
    let fixture = Fixture::open_capture(cx);

    fixture.act(cx, |window, cx| window.click(strings::SENSOR, cx));

    assert!(!fixture.keyboard.is_taken());
    assert!(!fixture.captures(cx));
}

#[gpui_kit::test]
fn closing_the_window_frees_the_keyboard(cx: &mut TestAppContext) {
    let fixture = Fixture::open_capture(cx);

    cx.update_window(fixture.window, |_, window, _| window.remove_window())
        .unwrap();
    cx.run_until_parked();

    assert!(!fixture.keyboard.is_taken());
    assert!(!fixture.captures(cx));
}

#[gpui_kit::test]
fn a_window_that_goes_behind_ends_only_a_capture_that_needs_it(cx: &mut TestAppContext) {
    let fixture = Fixture::open_capture(cx);

    VisualTestContext::from_window(fixture.window, cx).deactivate_window();

    assert_eq!(fixture.captures(cx), !KeyCapture::ENDS_WHEN_INACTIVE);
}
