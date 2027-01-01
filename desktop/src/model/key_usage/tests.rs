use super::*;

#[test]
fn modifiers_come_in_mask_order() {
    let modifiers = KeyModifiers {
        control: true,
        system: true,
        ..KeyModifiers::default()
    };

    assert_eq!(
        modifiers.keys(),
        [ShortcutKey::Modifier(1), ShortcutKey::Modifier(8)]
    );
}

#[test]
fn keys_have_the_names_on_the_keyboard() {
    let names = [
        (0x04, "A"),
        (0x1d, "Z"),
        (0x1e, "1"),
        (0x26, "9"),
        (0x27, "0"),
        (0x28, "Enter"),
        (0x2a, "Backspace"),
        (0x3a, "F1"),
        (0x45, "F12"),
        (0x4c, "Delete"),
        (0xfe, "Key 0xfe"),
    ];

    for (usage, expected) in names {
        assert_eq!(name(ShortcutKey::General(usage)), expected);
    }
}

#[test]
fn an_unknown_modifier_shows_its_mask() {
    assert_eq!(name(ShortcutKey::Modifier(16)), "Modifier 0x10");
}

#[test]
fn the_system_modifier_has_the_name_on_the_systems_keyboards() {
    let expected = if cfg!(target_os = "linux") {
        "Super"
    } else if cfg!(target_os = "macos") {
        "Cmd"
    } else {
        "Win"
    };

    assert_eq!(name(ShortcutKey::Modifier(8)), expected);
}
