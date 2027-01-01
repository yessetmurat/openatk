use std::ops::RangeInclusive;

use super::*;

/// More than the kernel's last key code.
const ALL_CODES: RangeInclusive<u32> = 0..=0x300;

#[test]
fn keys_map_by_position() {
    let keys = [
        (1, 0x29),
        (2, 0x1e),
        (10, 0x26),
        (11, 0x27),
        (12, 0x2d),
        (16, 0x14),
        (25, 0x13),
        (28, 0x28),
        (30, 0x04),
        (38, 0x0f),
        (41, 0x35),
        (43, 0x31),
        (44, 0x1d),
        (50, 0x10),
        (53, 0x38),
        (57, 0x2c),
        (59, 0x3a),
        (68, 0x43),
        (87, 0x44),
        (88, 0x45),
        (102, 0x4a),
        (103, 0x52),
        (104, 0x4b),
        (105, 0x50),
        (106, 0x4f),
        (107, 0x4d),
        (108, 0x51),
        (109, 0x4e),
        (111, 0x4c),
    ];

    for (code, usage) in keys {
        assert_eq!(KeyCode(code).usage(), Some(usage), "{code}");
    }
}

/// The usages are the ones of the Windows client, whose table is not compiled here.
#[test]
fn every_usage_has_one_key() {
    let expected: Vec<u8> = [0x04..=0x31, 0x33..=0x38, 0x3a..=0x45, 0x4a..=0x52]
        .into_iter()
        .flatten()
        .collect();

    let mut usages: Vec<u8> = ALL_CODES.filter_map(|code| KeyCode(code).usage()).collect();
    usages.sort_unstable();

    assert_eq!(usages, expected);
}

#[test]
fn other_keys_have_no_usage() {
    // The extra key of ISO keyboards, Print Screen, Mute, the keypad and the modifiers.
    for code in [
        0, 86, 99, 113, 71, 83, 96, 29, 42, 54, 56, 97, 100, 125, 126,
    ] {
        assert_eq!(KeyCode(code).usage(), None, "{code}");
    }
}

#[test]
fn modifiers_are_known_on_both_sides() {
    let modifiers: Vec<(u32, Modifier)> = ALL_CODES
        .filter_map(|code| Some((code, KeyCode(code).modifier()?)))
        .collect();

    assert_eq!(
        modifiers,
        [
            (29, Modifier::Control),
            (42, Modifier::Shift),
            (54, Modifier::Shift),
            (56, Modifier::Alt),
            (97, Modifier::Control),
            (100, Modifier::Alt),
            (125, Modifier::System),
            (126, Modifier::System),
        ]
    );
}
