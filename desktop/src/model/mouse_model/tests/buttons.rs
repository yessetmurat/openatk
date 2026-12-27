use openatk_core::settings::{
    Button, ButtonAction, DpiAction, MouseAction, ProfileAction, Shortcut, ShortcutKey,
};

use super::*;
use crate::model::{ButtonChange, KeyModifiers, strings};

const C: u8 = 0x06;
const RIGHT_CLICK: ButtonAction = ButtonAction::Mouse(MouseAction::Right);
const DPI_CYCLE: ButtonAction = ButtonAction::Dpi(DpiAction::Cycle);
const CONTROL: KeyModifiers = KeyModifiers {
    control: true,
    shift: false,
    alt: false,
    system: false,
};

fn control_c() -> Shortcut {
    Shortcut::from_keys(&[ShortcutKey::Modifier(1), ShortcutKey::General(C)]).unwrap()
}

/// A mouse whose left button is the only left click and whose first side button sends Ctrl+C.
fn fixture() -> Fixture {
    Fixture::with(|snapshot| {
        snapshot.buttons = vec![
            (Button::Left, ButtonAction::Mouse(MouseAction::Left)),
            (Button::Middle, ButtonAction::Shortcut),
            (Button::Side1, ButtonAction::Shortcut),
        ];
        snapshot.shortcuts = vec![(Button::Side1, control_c())];
    })
}

#[test]
fn a_harmless_change_is_sent_at_once() {
    let mut fixture = fixture();

    fixture
        .model
        .request(Button::Side1, ButtonChange::Action(DPI_CYCLE));

    assert_eq!(
        fixture.sent(),
        [MouseCommand::SetButton(Button::Side1, DPI_CYCLE)]
    );
}

#[test]
fn a_change_the_mouse_already_holds_sends_nothing() {
    let mut fixture = fixture();

    fixture.model.request(
        Button::Left,
        ButtonChange::Action(ButtonAction::Mouse(MouseAction::Left)),
    );
    fixture
        .model
        .request(Button::Side1, ButtonChange::Shortcut(control_c()));

    assert!(fixture.sent().is_empty());
}

#[test]
fn losing_the_last_left_click_waits_for_confirmation() {
    let mut fixture = fixture();

    fixture
        .model
        .request(Button::Left, ButtonChange::Action(RIGHT_CLICK));
    assert!(fixture.model.confirmation().is_some());
    assert!(fixture.sent().is_empty());

    fixture.model.confirm();
    assert_eq!(fixture.model.confirmation(), None);
    assert_eq!(
        fixture.sent(),
        [MouseCommand::SetButton(Button::Left, RIGHT_CLICK)]
    );
}

#[test]
fn a_cancelled_or_unplugged_confirmation_sends_nothing() {
    let mut fixture = fixture();

    fixture
        .model
        .request(Button::Left, ButtonChange::Action(RIGHT_CLICK));
    fixture.model.cancel_confirmation();
    fixture.model.confirm();
    fixture
        .model
        .request(Button::Left, ButtonChange::Action(RIGHT_CLICK));
    fixture.model.apply(MouseEvent::NotConnected);
    fixture.model.confirm();

    assert!(fixture.sent().is_empty());
}

#[test]
fn a_captured_key_becomes_the_shortcut() {
    let mut fixture = fixture();
    fixture.model.begin_capture(Button::Middle);

    fixture.model.capture_key(Some(C), CONTROL);

    assert_eq!(fixture.model.capture_button(), None);
    assert_eq!(
        fixture.sent(),
        [MouseCommand::SetShortcut(Button::Middle, control_c())]
    );
}

#[test]
fn a_captured_key_on_the_last_left_click_waits_for_confirmation() {
    let mut fixture = fixture();
    fixture.model.begin_capture(Button::Left);

    fixture.model.capture_key(Some(C), KeyModifiers::default());

    assert!(fixture.model.confirmation().is_some());
    assert!(fixture.sent().is_empty());
}

#[test]
fn a_refused_key_keeps_the_capture_open() {
    let mut fixture = fixture();
    fixture.model.begin_capture(Button::Middle);

    fixture.model.capture_key(None, KeyModifiers::default());
    assert_eq!(fixture.model.capture_message(), Some(strings::UNMAPPED_KEY));

    fixture.model.capture_key(
        Some(C),
        KeyModifiers {
            shift: true,
            alt: true,
            ..CONTROL
        },
    );
    assert_eq!(
        fixture.model.capture_message(),
        Some(strings::TOO_MANY_MODIFIERS)
    );
    assert_eq!(fixture.model.capture_button(), Some(Button::Middle));
}

#[test]
fn a_key_without_a_capture_sends_nothing() {
    let mut fixture = fixture();

    fixture.model.capture_key(Some(C), CONTROL);

    assert!(fixture.sent().is_empty());
}

#[test]
fn a_write_and_a_lost_mouse_close_the_capture() {
    let mut fixture = fixture();

    fixture.model.begin_capture(Button::Left);
    fixture.model.apply(MouseEvent::NotConnected);
    assert_eq!(fixture.model.capture_button(), None);

    fixture.receive(|_| {});
    fixture.model.begin_capture(Button::Left);
    fixture.model.select_polling(PollingRate::Hz500);
    assert_eq!(fixture.model.capture_button(), None);

    fixture.model.begin_capture(Button::Left);
    assert_eq!(fixture.model.capture_button(), None, "a write is in flight");
}

#[test]
fn shortcut_text_names_the_keys() {
    let fixture = fixture();

    assert_eq!(fixture.model.shortcut_text(Button::Side1), "Ctrl+C");
    assert_eq!(
        fixture.model.shortcut_text(Button::Middle),
        strings::UNKNOWN_SHORTCUT
    );
}

#[test]
fn profile_actions_follow_the_count_up_to_what_a_button_can_hold() {
    let action = |index| ButtonAction::Profile(ProfileAction::Profile(index));
    let two = Fixture::with(|snapshot| snapshot.profile_count = 2);
    let six = Fixture::with(|snapshot| snapshot.profile_count = 6);

    assert!(two.model.action_choices().contains(&action(1)));
    assert!(!two.model.action_choices().contains(&action(2)));
    assert!(six.model.action_choices().contains(&action(3)));
    assert!(!six.model.action_choices().contains(&action(4)));
}

#[test]
fn escape_closes_the_capture() {
    let mut fixture = fixture();
    fixture.model.begin_capture(Button::Middle);

    fixture
        .model
        .capture_key(Some(0x29), KeyModifiers::default());

    assert_eq!(fixture.model.capture_button(), None);
    assert!(fixture.sent().is_empty());
}
