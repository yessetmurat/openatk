use super::*;

fn options(enabled: &[bool]) -> Vec<PickerOption> {
    enabled
        .iter()
        .map(|&is_enabled| PickerOption {
            title: "option".into(),
            is_current: false,
            is_enabled,
        })
        .collect()
}

#[test]
fn the_arrows_skip_disabled_options_and_stop_at_the_ends() {
    let options = options(&[false, true, false, true]);

    assert_eq!(next_enabled(&options, None, 1), Some(1));
    assert_eq!(next_enabled(&options, None, -1), Some(3));
    assert_eq!(next_enabled(&options, Some(1), 1), Some(3));
    assert_eq!(next_enabled(&options, Some(3), 1), Some(3));
    assert_eq!(next_enabled(&options, Some(1), -1), Some(1));
}

#[test]
fn a_list_without_enabled_options_highlights_nothing() {
    assert_eq!(next_enabled(&options(&[false]), None, 1), None);
    assert_eq!(next_enabled(&[], None, -1), None);
}
