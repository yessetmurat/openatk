use super::*;
use crate::model::PickerChoice;

type Pick = fn(&mut MouseModel);

#[test]
fn picks_send_their_commands() {
    let picks: [(Pick, MouseCommand); 8] = [
        (|m| m.select_lift_off(12), MouseCommand::SetLiftOff(12)),
        (|m| m.select_debounce(4), MouseCommand::SetDebounce(4)),
        (
            |m| m.select_motion_sync(true),
            MouseCommand::SetMotionSync(true),
        ),
        (
            |m| m.select_linear_correction(true),
            MouseCommand::SetLinearCorrection(true),
        ),
        (
            |m| m.select_ripple_control(true),
            MouseCommand::SetRippleControl(true),
        ),
        (
            |m| m.select_far_distance(true),
            MouseCommand::SetFarDistance(true),
        ),
        (
            |m| m.select_angle_enabled(true),
            MouseCommand::SetAngleEnabled(true),
        ),
        (|m| m.select_sleep(60), MouseCommand::SetSleep(60)),
    ];

    for (pick, command) in picks {
        let mut fixture = Fixture::connected();

        pick(&mut fixture.model);

        assert_eq!(fixture.sent(), [command]);
        assert!(fixture.model.is_pending);
    }
}

#[test]
fn picking_the_current_value_sends_nothing() {
    let mut fixture = Fixture::connected();

    fixture.model.select_lift_off(7);
    fixture.model.select_debounce(0);
    fixture.model.select_motion_sync(false);
    fixture.model.select_linear_correction(false);
    fixture.model.select_ripple_control(false);
    fixture.model.select_far_distance(false);
    fixture.model.select_angle_enabled(false);

    assert!(fixture.sent().is_empty());
}

#[test]
fn an_unknown_setting_cannot_be_written() {
    let mut fixture = Fixture::with(|snapshot| {
        snapshot.lift_off_tenths = None;
        snapshot.debounce_ms = None;
        snapshot.motion_sync = None;
        snapshot.linear_correction = None;
        snapshot.ripple_control = None;
        snapshot.far_distance = None;
        snapshot.sleep_seconds = None;
    });

    fixture.model.select_lift_off(12);
    fixture.model.select_debounce(4);
    fixture.model.select_motion_sync(true);
    fixture.model.select_linear_correction(true);
    fixture.model.select_ripple_control(true);
    fixture.model.select_far_distance(true);
    fixture.model.select_sleep(60);

    assert!(fixture.sent().is_empty());
}

#[test]
fn values_off_the_list_are_shown_but_never_written() {
    let mut fixture = Fixture::connected();
    fixture.fail();

    fixture.model.select_sleep(10);
    fixture.model.select_sleep(45);
    fixture.model.select_debounce(3);
    fixture.model.select_lift_off(18);

    assert_eq!(
        fixture.model.sleep_choices().first(),
        Some(&PickerChoice {
            value: 10,
            is_selectable: false
        })
    );
    assert!(fixture.sent().is_empty());
}

#[test]
fn choices_follow_the_snapshot() {
    let fixture = Fixture::connected();

    let lift_off = fixture.model.lift_off_choices();
    let debounce = fixture.model.debounce_choices();

    assert!(lift_off.iter().map(|choice| choice.value).eq(7..=17));
    assert!(
        debounce
            .iter()
            .map(|choice| choice.value)
            .eq([0, 1, 2, 4, 8, 15, 20])
    );
}

#[test]
fn the_same_sleep_time_goes_out_only_after_a_failure() {
    let mut fixture = Fixture::with(|snapshot| snapshot.sleep_seconds = Some(60));

    fixture.model.select_sleep(60);
    assert!(fixture.sent().is_empty());

    fixture.fail();
    fixture.model.select_sleep(60);
    assert_eq!(fixture.sent(), [MouseCommand::SetSleep(60)]);
}

#[test]
fn debounce_below_four_milliseconds_warns() {
    for (debounce_ms, warns) in [
        (Some(0), true),
        (Some(2), true),
        (Some(4), false),
        (Some(20), false),
        (None, false),
    ] {
        let fixture = Fixture::with(|snapshot| snapshot.debounce_ms = debounce_ms);

        assert_eq!(
            fixture.model.shows_debounce_warning(),
            warns,
            "{debounce_ms:?}"
        );
    }
}
