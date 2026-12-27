use super::*;

const WINDOWS_KEY: ScanCode = ScanCode(0xe05b);

#[test]
fn a_modifier_sent_by_a_program_is_known_without_its_scan_code() {
    let left_windows = u32::from(VK_LWIN.0);

    assert_eq!(position(left_windows, 0x5b, true), WINDOWS_KEY);
    assert_eq!(position(left_windows, 0x5b, false), WINDOWS_KEY);
    assert_eq!(position(left_windows, 0, false), WINDOWS_KEY);
}

#[test]
fn the_control_key_of_alt_gr_stays_apart() {
    let left_control = u32::from(VK_LCONTROL.0);

    assert_eq!(position(left_control, 0x1d, false), ScanCode(0x1d));
    assert_eq!(
        position(left_control, 0x21d, false),
        ScanCode::ALT_GR_CONTROL
    );
}

#[test]
fn another_key_keeps_its_position() {
    assert_eq!(position(0x24, 0x47, true), ScanCode(0xe047));
    assert_eq!(position(0x24, 0x47, false), ScanCode(0x47));
}
