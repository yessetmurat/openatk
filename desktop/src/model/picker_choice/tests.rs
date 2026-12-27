use super::*;

fn values(choices: &[PickerChoice<u32>]) -> Vec<(u32, bool)> {
    choices
        .iter()
        .map(|choice| (choice.value, choice.is_selectable))
        .collect()
}

#[test]
fn a_listed_or_unknown_value_adds_no_entry() {
    let listed = PickerChoice::list(&[1, 2], Some(2));
    let unknown = PickerChoice::list(&[1, 2], None);

    assert_eq!(values(&listed), [(1, true), (2, true)]);
    assert_eq!(values(&unknown), [(1, true), (2, true)]);
}

#[test]
fn an_unlisted_value_sits_in_order_and_is_disabled() {
    let middle = PickerChoice::list(&[1, 3], Some(2));
    let last = PickerChoice::list(&[1, 3], Some(4));

    assert_eq!(values(&middle), [(1, true), (2, false), (3, true)]);
    assert_eq!(values(&last), [(1, true), (3, true), (4, false)]);
}
