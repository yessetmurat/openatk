use super::*;

const CONTROL: ScanCode = ScanCode(0x1d);
const RIGHT_ALT: ScanCode = ScanCode(0xe038);
const WINDOWS: ScanCode = ScanCode(0xe05b);
const L: ScanCode = ScanCode(0x26);
const L_USAGE: u8 = 0x0f;

fn press(modifiers: KeyModifiers) -> Outcome {
    Outcome::Press(KeyPress {
        usage: Some(L_USAGE),
        modifiers,
    })
}

#[test]
fn a_key_comes_with_the_modifiers_held() {
    let mut keys = HeldKeys::default();

    assert_eq!(keys.key_down(CONTROL, false), Outcome::Take);
    assert_eq!(keys.key_down(WINDOWS, false), Outcome::Take);
    assert_eq!(keys.key_up(CONTROL), Outcome::Take);

    assert_eq!(
        keys.key_down(L, false),
        press(KeyModifiers {
            system: true,
            ..KeyModifiers::default()
        })
    );
}

#[test]
fn an_auto_repeat_is_not_another_press() {
    let mut keys = HeldKeys::default();

    assert_eq!(keys.key_down(L, false), press(KeyModifiers::default()));
    assert_eq!(keys.key_down(L, false), Outcome::Take);
}

#[test]
fn a_key_held_before_the_capture_stays_the_systems() {
    let mut keys = HeldKeys::default();

    assert_eq!(keys.key_down(L, true), Outcome::Pass);
    assert_eq!(keys.key_up(L), Outcome::Pass);
}

#[test]
fn alt_gr_counts_as_alt_alone() {
    let mut keys = HeldKeys::default();

    assert_eq!(
        keys.key_down(ScanCode::ALT_GR_CONTROL, false),
        Outcome::Take
    );
    assert_eq!(keys.key_down(RIGHT_ALT, false), Outcome::Take);

    assert_eq!(
        keys.key_down(L, false),
        press(KeyModifiers {
            alt: true,
            ..KeyModifiers::default()
        })
    );
}

#[test]
fn a_modifier_held_before_the_capture_counts_until_it_is_released() {
    let mut keys = HeldKeys::new([CONTROL]);
    let control = KeyModifiers {
        control: true,
        ..KeyModifiers::default()
    };

    assert_eq!(keys.key_down(CONTROL, true), Outcome::Pass);
    assert_eq!(keys.key_down(L, false), press(control));
    assert_eq!(keys.key_up(L), Outcome::Take);

    assert_eq!(keys.key_up(CONTROL), Outcome::Pass);
    assert_eq!(keys.key_down(L, false), press(KeyModifiers::default()));
}
