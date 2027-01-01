use super::*;

#[test]
fn keys_map_by_position() {
    let keys = [
        (1, 0x29),
        (2, 0x1e),
        (11, 0x27),
        (12, 0x2d),
        (16, 0x14),
        (28, 0x28),
        (30, 0x04),
        (38, 0x0f),
        (43, 0x31),
        (44, 0x1d),
        (53, 0x38),
        (57, 0x2c),
        (59, 0x3a),
        (68, 0x43),
        (87, 0x44),
        (88, 0x45),
    ];

    for (code, expected) in keys {
        assert_eq!(usage(code), Some(expected), "{code}");
    }
}

#[test]
fn every_usage_has_one_key() {
    // Letters, digits, control keys and symbols, then the function keys.
    let expected: Vec<u8> = [0x04..=0x31, 0x33..=0x38, 0x3a..=0x45]
        .into_iter()
        .flatten()
        .collect();

    let mut usages: Vec<u8> = (0..=0xffff).filter_map(usage).collect();
    usages.sort_unstable();

    assert_eq!(usages, expected);
}

#[test]
fn the_modifiers_have_no_usage() {
    let modifiers: Vec<(u32, Modifier)> = (0..=0xffff)
        .filter_map(|code| Some((code, modifier(code)?)))
        .collect();

    assert_eq!(
        modifiers,
        [
            (29, Modifier::Control),
            (42, Modifier::Shift),
            (54, Modifier::Shift),
            (56, Modifier::Alt),
        ]
    );
    for (code, _) in modifiers {
        assert_eq!(usage(code), None, "{code}");
    }
}
