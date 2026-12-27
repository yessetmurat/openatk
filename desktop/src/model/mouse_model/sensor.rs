//! The sensor settings.

use openatk_core::device::MouseCommand;

use crate::model::{MouseModel, PickerChoice};

/// The lowest debounce time that does not need a warning, in milliseconds.
const SAFE_DEBOUNCE_MS: u8 = 4;

impl MouseModel {
    /// Returns the entries of the lift-off picker, in tenths of a millimetre.
    #[must_use]
    pub fn lift_off_choices(&self) -> Vec<PickerChoice<u8>> {
        self.snapshot.as_ref().map_or_else(Vec::new, |snapshot| {
            let heights: Vec<u8> = snapshot.lift_off_range().collect();

            PickerChoice::list(&heights, snapshot.lift_off_tenths)
        })
    }

    /// Returns the entries of the debounce picker, in milliseconds.
    #[must_use]
    pub fn debounce_choices(&self) -> Vec<PickerChoice<u8>> {
        self.snapshot.as_ref().map_or_else(Vec::new, |snapshot| {
            PickerChoice::list(&snapshot.debounce_options_ms, snapshot.debounce_ms)
        })
    }

    /// Returns the entries of the sleep picker, in seconds.
    #[must_use]
    pub fn sleep_choices(&self) -> Vec<PickerChoice<u16>> {
        self.snapshot.as_ref().map_or_else(Vec::new, |snapshot| {
            PickerChoice::list(&snapshot.sleep_options_seconds, snapshot.sleep_seconds)
        })
    }

    /// Returns whether the debounce time is low enough to warn about.
    #[must_use]
    pub fn shows_debounce_warning(&self) -> bool {
        self.snapshot
            .as_ref()
            .and_then(|snapshot| snapshot.debounce_ms)
            .is_some_and(|debounce_ms| debounce_ms < SAFE_DEBOUNCE_MS)
    }

    /// Sets the lift-off height to a listed value, unless it is the current one.
    pub fn select_lift_off(&mut self, tenths: u8) {
        let current = self.snapshot.as_ref().and_then(|s| s.lift_off_tenths);

        if is_new_pick(tenths, current, &self.lift_off_choices()) {
            self.write(MouseCommand::SetLiftOff(tenths));
        }
    }

    /// Sets the debounce time to a listed value, unless it is the current one.
    pub fn select_debounce(&mut self, milliseconds: u8) {
        let current = self.snapshot.as_ref().and_then(|s| s.debounce_ms);

        if is_new_pick(milliseconds, current, &self.debounce_choices()) {
            self.write(MouseCommand::SetDebounce(milliseconds));
        }
    }

    /// Sets the sleep time to a listed value.
    ///
    /// The current value goes out again only after a failure. One pick makes several writes and the
    /// snapshot shows only the first, so writing it again is the only way to heal a pick that was
    /// half applied.
    pub fn select_sleep(&mut self, seconds: u16) {
        let Some(current) = self.snapshot.as_ref().and_then(|s| s.sleep_seconds) else {
            return;
        };

        let changes = seconds != current || self.error_text.is_some();

        if changes && is_listed(seconds, &self.sleep_choices()) {
            self.write(MouseCommand::SetSleep(seconds));
        }
    }

    /// Turns motion sync on or off, unless it already is.
    pub fn select_motion_sync(&mut self, is_enabled: bool) {
        let current = self.snapshot.as_ref().and_then(|s| s.motion_sync);

        self.toggle(current, is_enabled, MouseCommand::SetMotionSync);
    }

    /// Turns linear correction on or off, unless it already is.
    pub fn select_linear_correction(&mut self, is_enabled: bool) {
        let current = self.snapshot.as_ref().and_then(|s| s.linear_correction);

        self.toggle(current, is_enabled, MouseCommand::SetLinearCorrection);
    }

    /// Turns ripple control on or off, unless it already is.
    pub fn select_ripple_control(&mut self, is_enabled: bool) {
        let current = self.snapshot.as_ref().and_then(|s| s.ripple_control);

        self.toggle(current, is_enabled, MouseCommand::SetRippleControl);
    }

    /// Turns far distance mode on or off, unless it already is.
    pub fn select_far_distance(&mut self, is_enabled: bool) {
        let current = self.snapshot.as_ref().and_then(|s| s.far_distance);

        self.toggle(current, is_enabled, MouseCommand::SetFarDistance);
    }

    /// Turns the sensor angle on or off, unless it already is.
    pub fn select_angle_enabled(&mut self, is_enabled: bool) {
        let angle = self.snapshot.as_ref().and_then(|s| s.angle);
        let current = angle.and_then(|angle| angle.enabled);

        self.toggle(current, is_enabled, MouseCommand::SetAngleEnabled);
    }

    fn toggle(
        &mut self,
        current: Option<bool>,
        is_enabled: bool,
        command: fn(bool) -> MouseCommand,
    ) {
        if current.is_some_and(|current| current != is_enabled) {
            self.write(command(is_enabled));
        }
    }
}

/// Returns whether `value` is a listed value other than the `current` one, which must be known.
fn is_new_pick<T: Copy + PartialOrd>(
    value: T,
    current: Option<T>,
    choices: &[PickerChoice<T>],
) -> bool {
    current.is_some_and(|current| current != value) && is_listed(value, choices)
}

fn is_listed<T: Copy + PartialOrd>(value: T, choices: &[PickerChoice<T>]) -> bool {
    choices
        .iter()
        .any(|choice| choice.is_selectable && choice.value == value)
}
