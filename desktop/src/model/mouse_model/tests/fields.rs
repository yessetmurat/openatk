use openatk_core::device::AngleValue;
use openatk_core::settings::DpiStage;

use super::*;
use crate::model::test_support::stages;

fn stage_write(index: u8, dpi: u32) -> MouseCommand {
    MouseCommand::SetStageDpi(index, DpiStage { x: dpi, y: dpi })
}

#[test]
fn typed_text_shows_only_in_its_field() {
    let mut fixture = Fixture::connected();

    fixture.model.edit_field(Field::Stage(1), "90");

    assert_eq!(fixture.model.field_text(Field::Stage(1)), "90");
    assert_eq!(fixture.model.field_text(Field::Stage(2)), "1200");
}

#[test]
fn commit_without_an_edit_sends_nothing() {
    let mut fixture = Fixture::with(|snapshot| snapshot.stages = stages(&[400, 12345]));

    fixture.model.commit_field(Field::Stage(0));
    fixture.model.edit_field(Field::Stage(1), "12345");
    fixture.model.commit_field(Field::Stage(1));

    assert!(fixture.sent().is_empty());
}

#[test]
fn a_commit_snaps_to_the_grid_and_stays_until_the_mouse_answers() {
    let mut fixture = Fixture::connected();
    fixture.model.edit_field(Field::Stage(1), "1234");

    fixture.model.commit_field(Field::Stage(1));
    fixture.model.commit_field(Field::Stage(1));
    fixture.model.discard_field_edit();
    assert_eq!(fixture.sent(), [stage_write(1, 1230)]);
    assert_eq!(fixture.model.field_text(Field::Stage(1)), "1234");

    fixture.receive(|snapshot| snapshot.stages = stages(&[400, 1230, 1200, 1600]));
    assert_eq!(fixture.model.field_text(Field::Stage(1)), "1230");
}

#[test]
fn a_failed_commit_shows_the_real_value() {
    let mut fixture = Fixture::connected();
    fixture.model.edit_field(Field::Stage(1), "1234");
    fixture.model.commit_field(Field::Stage(1));

    fixture.fail();

    assert_eq!(fixture.model.field_text(Field::Stage(1)), "800");
}

#[test]
fn text_that_makes_no_write_is_dropped() {
    let mut fixture = Fixture::connected();

    for text in ["", "abc", "12a", "-5", "1.5", "99999999999", "404"] {
        fixture.model.edit_field(Field::Stage(0), text);
        fixture.model.commit_field(Field::Stage(0));

        assert_eq!(fixture.model.field_text(Field::Stage(0)), "400", "{text}");
    }

    assert!(fixture.sent().is_empty());
}

#[test]
fn a_stage_with_split_axes_is_read_only() {
    let mut fixture = Fixture::with(|snapshot| snapshot.stages = vec![DpiStage { x: 400, y: 800 }]);
    fixture.model.edit_field(Field::Stage(0), "1000");

    fixture.model.commit_field(Field::Stage(0));

    assert!(fixture.sent().is_empty());
}

#[test]
fn a_commit_outside_the_stages_or_without_a_mouse_sends_nothing() {
    let mut connected = Fixture::connected();
    let mut disconnected = Fixture::disconnected();

    connected.model.edit_field(Field::Stage(4), "800");
    connected.model.commit_field(Field::Stage(4));
    disconnected.model.edit_field(Field::Stage(0), "800");
    disconnected.model.commit_field(Field::Stage(0));

    assert!(connected.sent().is_empty());
    assert!(disconnected.sent().is_empty());
}

#[test]
fn a_draft_is_cleared_by_a_snapshot_and_a_failure() {
    let mut fixture = Fixture::connected();

    fixture.model.edit_field(Field::Stage(0), "900");
    fixture.receive(|_| {});
    fixture.model.commit_field(Field::Stage(0));
    fixture.model.edit_field(Field::Stage(0), "900");
    fixture.fail();
    fixture.model.commit_field(Field::Stage(0));

    assert!(fixture.sent().is_empty());
}

#[test]
fn a_draft_survives_the_battery_and_a_refresh() {
    let mut fixture = Fixture::connected();
    fixture.model.edit_field(Field::Stage(0), "900");

    fixture.model.apply(MouseEvent::Battery(Battery {
        percent: 50,
        charging: false,
    }));
    fixture.model.refresh();

    assert_eq!(fixture.model.field_text(Field::Stage(0)), "900");
}

#[test]
fn an_edit_during_a_write_is_ignored() {
    let mut fixture = Fixture::connected();
    fixture.model.select_polling(PollingRate::Hz500);

    fixture.model.edit_field(Field::Stage(0), "900");

    assert_eq!(fixture.model.field_text(Field::Stage(0)), "400");
}

#[test]
fn an_edit_in_another_field_commits_the_live_draft_and_is_dropped() {
    let mut fixture = Fixture::connected();
    fixture.model.edit_field(Field::Stage(1), "900");

    fixture.model.edit_field(Field::Stage(2), "1500");

    assert_eq!(fixture.sent(), [stage_write(1, 900)]);
    assert_eq!(fixture.model.field_text(Field::Stage(2)), "1200");
}

#[test]
fn an_edit_in_another_field_is_kept_when_nothing_was_written() {
    let mut fixture = Fixture::connected();
    fixture.model.edit_field(Field::Stage(1), "abc");

    fixture.model.edit_field(Field::Stage(2), "1500");

    assert_eq!(fixture.model.field_text(Field::Stage(1)), "800");
    assert_eq!(fixture.model.field_text(Field::Stage(2)), "1500");
}

#[test]
fn an_echo_from_another_field_keeps_the_draft() {
    let mut fixture = Fixture::connected();
    fixture.model.edit_field(Field::Stage(1), "900");

    fixture.model.edit_field(Field::Stage(2), "1200");
    fixture.model.commit_field(Field::Stage(1));

    assert_eq!(fixture.sent(), [stage_write(1, 900)]);
}

#[test]
fn a_discarded_draft_sends_nothing() {
    let mut fixture = Fixture::connected();
    fixture.model.edit_field(Field::Stage(0), "900");

    fixture.model.discard_field_edit();
    fixture.model.commit_field(Field::Stage(0));

    assert!(fixture.sent().is_empty());
    assert_eq!(fixture.model.field_text(Field::Stage(0)), "400");
}

#[test]
fn an_angle_commits_inside_the_range_only() {
    for degrees in [-30, -1, 1, 30] {
        let mut fixture = Fixture::connected();
        fixture.model.edit_field(Field::Angle, &degrees.to_string());

        fixture.model.commit_field(Field::Angle);

        assert_eq!(fixture.sent(), [MouseCommand::SetAngle(degrees)]);
    }

    for text in ["31", "-31", "128", "", "-", "abc", "1.5", "00"] {
        let mut fixture = Fixture::connected();
        fixture.model.edit_field(Field::Angle, text);

        fixture.model.commit_field(Field::Angle);

        assert!(fixture.sent().is_empty(), "{text}");
        assert_eq!(fixture.model.field_text(Field::Angle), "0", "{text}");
    }
}

#[test]
fn an_unknown_angle_cannot_be_written() {
    let unknown = AngleValue {
        degrees: None,
        enabled: None,
    };

    for angle in [None, Some(unknown)] {
        let mut fixture = Fixture::with(|snapshot| snapshot.angle = angle);

        fixture.model.edit_field(Field::Angle, "5");
        fixture.model.commit_field(Field::Angle);
        fixture.model.select_angle_enabled(true);

        assert!(fixture.sent().is_empty());
    }
}
