use super::*;
use crate::model::test_support::stages;
use crate::model::{MenuTarget, PickerChoice};

#[test]
fn a_pick_is_shown_only_after_the_mouse_confirms_it() {
    let mut fixture = Fixture::connected();

    fixture.model.select_polling(PollingRate::Hz500);

    assert_eq!(
        fixture.model.snapshot().unwrap().polling,
        PollingRate::Hz250
    );
    assert_eq!(
        fixture.sent(),
        [MouseCommand::SetPolling(PollingRate::Hz500)]
    );
}

#[test]
fn picking_the_current_value_sends_nothing() {
    let mut fixture = Fixture::connected();

    fixture.model.select_polling(PollingRate::Hz250);
    fixture.model.select_stage(1);
    fixture.model.select_profile(1);

    assert!(fixture.sent().is_empty());
}

#[test]
fn a_rate_that_is_not_offered_is_never_written() {
    let mut fixture = Fixture::connected();

    fixture.model.select_polling(PollingRate::Hz8000);

    assert!(fixture.sent().is_empty());
}

#[test]
fn a_stage_is_selected_by_its_index() {
    let mut fixture = Fixture::connected();

    fixture.model.select_stage(4);
    fixture.model.select_stage(3);

    assert_eq!(fixture.sent(), [MouseCommand::SetCurrentStage(3)]);
}

#[test]
fn the_stage_count_stays_between_one_and_eight() {
    let mut lowest = Fixture::with(|snapshot| snapshot.stages = stages(&[800]));
    let mut highest = Fixture::with(|snapshot| snapshot.stages = stages(&[800; 8]));

    lowest.model.change_stage_count(-1);
    highest.model.change_stage_count(1);
    assert!(lowest.sent().is_empty());
    assert!(highest.sent().is_empty());

    lowest.model.change_stage_count(1);
    assert_eq!(lowest.sent(), [MouseCommand::SetStageCount(2)]);
}

#[test]
fn a_profile_is_picked_from_the_window_and_the_menu() {
    let mut window = Fixture::connected();
    let mut menu = Fixture::connected();

    window.model.select_profile(3);
    menu.model.pick(MenuTarget::Profile(2));

    assert_eq!(window.sent(), [MouseCommand::SetProfile(3)]);
    assert_eq!(menu.sent(), [MouseCommand::SetProfile(2)]);
}

#[test]
fn the_current_profile_goes_out_again_after_a_failure() {
    let mut fixture = Fixture::connected();
    fixture.fail();

    fixture.model.select_profile(1);

    assert_eq!(fixture.sent(), [MouseCommand::SetProfile(1)]);
    assert_eq!(fixture.model.error_text(), None);
}

#[test]
fn a_profile_above_the_count_is_shown_but_never_written() {
    let mut fixture = Fixture::with(|snapshot| snapshot.profile = 7);
    fixture.fail();

    fixture.model.select_profile(7);

    assert_eq!(
        fixture.model.profile_choices().last(),
        Some(&PickerChoice {
            value: 7,
            is_selectable: false
        })
    );
    assert!(fixture.sent().is_empty());
}
