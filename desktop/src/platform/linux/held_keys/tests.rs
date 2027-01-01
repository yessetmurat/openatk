use super::*;

const CONTROL: KeyCode = KeyCode(29);
const RIGHT_ALT: KeyCode = KeyCode(100);
const SUPER: KeyCode = KeyCode(125);
const K: KeyCode = KeyCode(37);
const L: KeyCode = KeyCode(38);
const L_USAGE: u8 = 0x0f;
const MUTE: KeyCode = KeyCode(113);

fn press(modifiers: KeyModifiers) -> Option<KeyPress> {
    Some(KeyPress {
        usage: Some(L_USAGE),
        modifiers,
    })
}

#[test]
fn a_released_key_comes_with_the_modifiers_of_its_press() {
    let mut keys = HeldKeys::default();
    keys.key_down(CONTROL);
    keys.key_down(SUPER);
    keys.key_down(RIGHT_ALT);
    keys.key_up(CONTROL);
    keys.key_down(L);
    keys.key_up(SUPER);
    keys.key_down(CONTROL);

    assert_eq!(
        keys.key_up(L),
        press(KeyModifiers {
            alt: true,
            system: true,
            ..KeyModifiers::default()
        })
    );
    assert_eq!(keys.key_up(L), None, "a press counts once");
}

#[test]
fn a_modifier_alone_is_not_a_press() {
    let mut keys = HeldKeys::default();

    keys.key_down(SUPER);

    assert_eq!(keys.key_up(SUPER), None);
}

#[test]
fn a_key_the_mouse_cannot_send_is_a_press_without_a_usage() {
    let mut keys = HeldKeys::default();

    keys.key_down(MUTE);

    assert_eq!(
        keys.key_up(MUTE),
        Some(KeyPress {
            usage: None,
            modifiers: KeyModifiers::default(),
        })
    );
}

#[test]
fn an_auto_repeat_is_not_another_press() {
    let mut keys = HeldKeys::default();

    keys.key_down(L);
    keys.key_down(CONTROL);
    keys.key_down(L);

    assert_eq!(keys.key_up(L), press(KeyModifiers::default()));
}

#[test]
fn of_two_keys_held_together_the_newer_counts() {
    let mut keys = HeldKeys::default();

    keys.key_down(K);
    keys.key_down(L);

    assert_eq!(keys.key_up(K), None);
    assert_eq!(keys.key_up(L), press(KeyModifiers::default()));
}

#[test]
fn a_modifier_held_before_the_capture_counts_until_it_is_released() {
    let mut keys = HeldKeys::new([CONTROL]);
    let control = KeyModifiers {
        control: true,
        ..KeyModifiers::default()
    };

    keys.key_down(L);
    assert_eq!(keys.key_up(L), press(control));

    keys.key_up(CONTROL);
    keys.key_down(L);
    assert_eq!(keys.key_up(L), press(KeyModifiers::default()));
}

#[test]
fn a_key_held_before_the_capture_is_not_a_press() {
    let mut keys = HeldKeys::new([L]);

    keys.key_down(L);

    assert_eq!(keys.key_up(L), None);
}

#[test]
fn nothing_is_held_after_a_clear() {
    let mut keys = HeldKeys::new([CONTROL]);
    keys.key_down(L);

    keys.clear();
    assert_eq!(keys.key_up(L), None);

    keys.key_down(L);
    assert_eq!(keys.key_up(L), press(KeyModifiers::default()));
}
