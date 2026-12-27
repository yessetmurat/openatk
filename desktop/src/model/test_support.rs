//! Stand-ins for the mouse and its service.

use std::cell::{Cell, RefCell};
use std::io;
use std::path::Path;
use std::rc::Rc;

use openatk_core::device::{AngleValue, Battery, MouseCommand, MouseSnapshot};
use openatk_core::settings::{DpiStage, FirmwareVersion, PollingRate, Sensor};

use crate::model::{CommandSink, LoginItem, Preferences};

/// Records the commands it is sent.
#[derive(Debug, Clone, Default)]
pub struct RecordingSink {
    commands: Rc<RefCell<Vec<MouseCommand>>>,
}

impl RecordingSink {
    /// Returns the commands sent so far.
    #[must_use]
    pub fn commands(&self) -> Vec<MouseCommand> {
        self.commands.borrow().clone()
    }
}

impl CommandSink for RecordingSink {
    fn send(&self, command: MouseCommand) {
        self.commands.borrow_mut().push(command);
    }
}

/// Returns a snapshot like the real mouse's.
#[must_use]
pub fn sample_snapshot() -> MouseSnapshot {
    MouseSnapshot {
        model_name: "Sample Mouse".to_owned(),
        cid: 2,
        mid: 50,
        profile: 1,
        profile_count: 4,
        battery: Battery {
            percent: 87,
            charging: false,
        },
        on_cable: false,
        polling: PollingRate::Hz250,
        polling_rates: vec![
            PollingRate::Hz125,
            PollingRate::Hz250,
            PollingRate::Hz500,
            PollingRate::Hz1000,
        ],
        sensor: Sensor::Paw3950Ultra,
        current_stage: 1,
        stages: stages(&[400, 800, 1200, 1600]),
        buttons: Vec::new(),
        shortcuts: Vec::new(),
        firmware: Some(FirmwareVersion { major: 3, minor: 1 }),
        dongle_firmware: Some(FirmwareVersion { major: 1, minor: 2 }),
        lift_off_tenths: Some(7),
        debounce_ms: Some(0),
        debounce_options_ms: vec![0, 1, 2, 4, 8, 15, 20],
        motion_sync: Some(false),
        linear_correction: Some(false),
        ripple_control: Some(false),
        sleep_seconds: Some(10),
        sleep_options_seconds: vec![30, 60, 120, 180, 300, 1200, 1500, 1800],
        angle: Some(AngleValue {
            degrees: Some(0),
            enabled: Some(false),
        }),
        far_distance: Some(false),
    }
}

/// Returns stages with equal axes.
#[must_use]
pub fn stages(dpi: &[u32]) -> Vec<DpiStage> {
    dpi.iter().map(|&dpi| DpiStage { x: dpi, y: dpi }).collect()
}

/// Returns the default preferences, which are saved in `folder`.
#[must_use]
pub fn preferences_in(folder: &Path) -> Preferences {
    Preferences::load(&folder.join("preferences.json"))
}

/// A login item without the system.
#[derive(Debug, Clone, Default)]
pub struct FakeLoginItem {
    is_enabled: Rc<Cell<bool>>,
    refuses: Rc<Cell<bool>>,
}

impl FakeLoginItem {
    /// Makes every later change fail, or work again.
    pub fn refuse_changes(&self, refuses: bool) {
        self.refuses.set(refuses);
    }
}

impl LoginItem for FakeLoginItem {
    fn is_enabled(&self) -> bool {
        self.is_enabled.get()
    }

    fn set_enabled(&self, is_enabled: bool) -> io::Result<()> {
        if self.refuses.get() {
            return Err(io::ErrorKind::PermissionDenied.into());
        }

        self.is_enabled.set(is_enabled);

        Ok(())
    }
}
