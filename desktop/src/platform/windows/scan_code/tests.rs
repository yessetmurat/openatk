use std::collections::HashSet;

use super::*;

#[test]
fn keys_map_by_position() {
    let keys = [
        (0x01, 0x29),
        (0x02, 0x1e),
        (0x0a, 0x26),
        (0x0b, 0x27),
        (0x10, 0x14),
        (0x19, 0x13),
        (0x1c, 0x28),
        (0x1e, 0x04),
        (0x26, 0x0f),
        (0x2c, 0x1d),
        (0x2e, 0x06),
        (0x32, 0x10),
        (0x3b, 0x3a),
        (0x44, 0x43),
        (0x57, 0x44),
        (0x58, 0x45),
        (0xe04f, 0x4d),
        (0xe048, 0x52),
    ];

    for (code, usage) in keys {
        assert_eq!(ScanCode(code).usage(), Some(usage), "{code:#x}");
    }
}

#[test]
fn every_usage_has_one_key() {
    let usages: Vec<u8> = (0..=0xe0ff)
        .filter_map(|code| ScanCode(code).usage())
        .collect();
    let distinct: HashSet<u8> = usages.iter().copied().collect();

    // 26 letters, 10 digits, 12 function keys, 5 control keys, 11 symbols, 9 navigation keys.
    assert_eq!(usages.len(), 73);
    assert_eq!(distinct.len(), usages.len());
}

#[test]
fn keypad_and_modifier_keys_have_no_usage() {
    for code in [0x47, 0x53, 0x1d, 0x2a, 0x36, 0x38, 0xe05b, 0x21d, 0] {
        assert_eq!(ScanCode(code).usage(), None, "{code:#x}");
    }
}
