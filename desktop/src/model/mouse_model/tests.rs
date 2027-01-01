use openatk_core::device::{Battery, MouseCommand, MouseError, MouseEvent, MouseSnapshot};
use openatk_core::settings::PollingRate;

use super::*;
use crate::model::test_support::{RecordingSink, sample_snapshot};
use crate::model::{BatteryDisplay, Field};

mod buttons;
mod fields;
mod performance;
mod sensor;

/// A model and the commands it sent.
struct Fixture {
    model: MouseModel,
    sink: RecordingSink,
}

impl Fixture {
    fn disconnected() -> Self {
        let sink = RecordingSink::default();

        Self {
            model: MouseModel::new(Box::new(sink.clone())),
            sink,
        }
    }

    fn connected() -> Self {
        Self::with(|_| {})
    }

    fn with(change: impl FnOnce(&mut MouseSnapshot)) -> Self {
        let mut fixture = Self::disconnected();
        fixture.receive(change);

        fixture
    }

    fn receive(&mut self, change: impl FnOnce(&mut MouseSnapshot)) {
        let mut snapshot = sample_snapshot();
        change(&mut snapshot);

        self.model.apply(MouseEvent::Snapshot(snapshot));
    }

    fn fail(&mut self) {
        self.model
            .apply(MouseEvent::CommandFailed(MouseError::Timeout));
    }

    fn sent(&self) -> Vec<MouseCommand> {
        self.sink.commands()
    }
}

#[test]
fn starts_not_connected() {
    let fixture = Fixture::disconnected();

    assert_eq!(fixture.model.snapshot(), None);
    assert_eq!(fixture.model.error_text(), None);
    assert!(fixture.sent().is_empty());
}

#[test]
fn snapshot_ends_a_write() {
    let mut fixture = Fixture::connected();
    fixture.model.select_polling(PollingRate::Hz500);

    fixture.receive(|snapshot| snapshot.polling = PollingRate::Hz500);

    assert!(!fixture.model.is_pending);
    assert_eq!(
        fixture.model.snapshot().unwrap().polling,
        PollingRate::Hz500
    );
}

#[test]
fn failure_keeps_the_real_value_and_sets_the_error() {
    let mut fixture = Fixture::connected();
    fixture.model.select_polling(PollingRate::Hz500);

    fixture.fail();

    assert!(!fixture.model.is_pending);
    assert_eq!(fixture.model.error_text(), Some("the mouse did not answer"));
    assert_eq!(
        fixture.model.snapshot().unwrap().polling,
        PollingRate::Hz250
    );
}

#[test]
fn error_stays_until_the_next_write() {
    let mut fixture = Fixture::connected();
    fixture.fail();

    fixture.receive(|_| {});
    fixture.model.apply(MouseEvent::NotConnected);
    fixture.receive(|_| {});
    fixture.model.refresh();
    fixture.model.set_background_polling(true);
    assert!(fixture.model.error_text().is_some());

    fixture.model.select_polling(PollingRate::Hz500);
    assert_eq!(fixture.model.error_text(), None);
}

#[test]
fn a_connection_clears_the_error_of_connecting() {
    let mut fixture = Fixture::disconnected();
    fixture
        .model
        .apply(MouseEvent::CommandFailed(MouseError::AccessDenied));
    assert!(fixture.model.error_text().is_some());

    fixture.receive(|_| {});

    assert_eq!(fixture.model.error_text(), None);
}

#[test]
fn a_refused_cable_is_forgotten_once_it_connects() {
    let mut fixture = Fixture::connected();
    fixture
        .model
        .apply(MouseEvent::CommandFailed(MouseError::AccessDenied));
    assert!(fixture.model.error_text().is_some());

    fixture.receive(|_| {});

    assert_eq!(fixture.model.error_text(), None);
}

#[test]
fn a_snapshot_after_a_failed_write_keeps_its_error() {
    let mut fixture = Fixture::connected();
    fixture.fail();

    fixture.receive(|_| {});

    assert_eq!(fixture.model.error_text(), Some("the mouse did not answer"));
}

#[test]
fn not_connected_clears_everything_about_the_mouse() {
    let mut fixture = Fixture::connected();
    fixture.model.select_polling(PollingRate::Hz500);

    fixture.model.apply(MouseEvent::NotConnected);

    assert_eq!(fixture.model.snapshot(), None);
    assert!(!fixture.model.is_pending);
}

#[test]
fn battery_updates_the_snapshot_only_when_there_is_one() {
    let battery = Battery {
        percent: 50,
        charging: true,
    };
    let mut disconnected = Fixture::disconnected();
    let mut connected = Fixture::connected();

    disconnected.model.apply(MouseEvent::Battery(battery));
    connected.model.apply(MouseEvent::Battery(battery));

    assert_eq!(disconnected.model.snapshot(), None);
    assert_eq!(connected.model.snapshot().unwrap().battery, battery);
}

#[test]
fn battery_on_the_cable_stays_charging() {
    let mut fixture = Fixture::with(|snapshot| snapshot.on_cable = true);

    fixture.model.apply(MouseEvent::Battery(Battery {
        percent: 85,
        charging: false,
    }));

    assert_eq!(
        BatteryDisplay::from(fixture.model.snapshot().unwrap()),
        BatteryDisplay::Charging
    );
}

#[test]
fn only_one_write_is_in_flight() {
    let mut fixture = Fixture::connected();

    fixture.model.select_polling(PollingRate::Hz500);
    fixture.model.select_polling(PollingRate::Hz1000);
    fixture.model.refresh();

    assert_eq!(
        fixture.sent(),
        [MouseCommand::SetPolling(PollingRate::Hz500)]
    );
}

#[test]
fn background_polling_goes_out_during_a_write() {
    let mut fixture = Fixture::connected();
    fixture.model.select_polling(PollingRate::Hz500);

    fixture.model.set_background_polling(false);

    assert_eq!(
        fixture.sent(),
        [
            MouseCommand::SetPolling(PollingRate::Hz500),
            MouseCommand::SetBackgroundPolling(false)
        ]
    );
}

#[test]
fn refresh_is_not_a_write() {
    let fixture = Fixture::disconnected();

    fixture.model.refresh();

    assert!(!fixture.model.is_pending);
    assert_eq!(fixture.sent(), [MouseCommand::Refresh]);
}

#[test]
fn not_connected_drops_typed_text() {
    let mut fixture = Fixture::connected();
    fixture.model.edit_field(Field::Stage(0), "900");

    fixture.model.apply(MouseEvent::NotConnected);
    fixture.receive(|_| {});

    assert_eq!(fixture.model.field_text(Field::Stage(0)), "400");
}
