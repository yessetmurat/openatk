//! Polling rate, DPI stages and profiles.

use std::ops::RangeInclusive;

use openatk_core::device::MouseCommand;
use openatk_core::settings::PollingRate;

use crate::model::{MouseModel, PickerChoice};

impl MouseModel {
    /// The numbers of DPI stages the mouse accepts.
    pub const STAGE_COUNT_RANGE: RangeInclusive<usize> = 1..=8;

    /// Returns the entries of the polling rate picker.
    #[must_use]
    pub fn polling_choices(&self) -> Vec<PickerChoice<PollingRate>> {
        self.snapshot.as_ref().map_or_else(Vec::new, |snapshot| {
            PickerChoice::list(&snapshot.polling_rates, Some(snapshot.polling))
        })
    }

    /// Returns the entries of the profile picker. The mouse's byte is passed on unchecked, so an
    /// active profile outside the count shows as itself, disabled.
    #[must_use]
    pub fn profile_choices(&self) -> Vec<PickerChoice<u8>> {
        self.snapshot.as_ref().map_or_else(Vec::new, |snapshot| {
            let profiles: Vec<u8> = (0..snapshot.profile_count).collect();

            PickerChoice::list(&profiles, Some(snapshot.profile))
        })
    }

    /// Sets the polling rate, unless it is the current one or the mouse does not offer it.
    pub fn select_polling(&mut self, rate: PollingRate) {
        let is_offered = self.snapshot.as_ref().is_some_and(|snapshot| {
            snapshot.polling != rate && snapshot.polling_rates.contains(&rate)
        });

        if is_offered {
            self.write(MouseCommand::SetPolling(rate));
        }
    }

    /// Makes the stage at `index` the current one, unless it already is.
    pub fn select_stage(&mut self, index: usize) {
        let Some(snapshot) = &self.snapshot else {
            return;
        };

        if index >= snapshot.stages.len() || index == usize::from(snapshot.current_stage) {
            return;
        }

        if let Ok(index) = u8::try_from(index) {
            self.write(MouseCommand::SetCurrentStage(index));
        }
    }

    /// Makes the profile at `index` the active one, unless it already is. An index the mouse does
    /// not offer is never written.
    ///
    /// The current value goes out again only after a failure: the switch may have worked and the
    /// snapshot after it failed, so the mouse can be on another profile than the one shown.
    pub fn select_profile(&mut self, index: u8) {
        let has_failed = self.error_text.is_some();
        let is_offered = self.snapshot.as_ref().is_some_and(|snapshot| {
            (index != snapshot.profile || has_failed) && index < snapshot.profile_count
        });

        if is_offered {
            self.write(MouseCommand::SetProfile(index));
        }
    }

    /// Returns the number of stages after adding `delta`, or `None` when the mouse does not accept
    /// it.
    #[must_use]
    pub fn stage_count_after(&self, delta: isize) -> Option<u8> {
        let count = self.snapshot.as_ref()?.stages.len();
        let changed = count.checked_add_signed(delta)?;

        Self::STAGE_COUNT_RANGE
            .contains(&changed)
            .then(|| u8::try_from(changed).ok())
            .flatten()
    }

    /// Adds `delta` to the number of stages, within [`Self::STAGE_COUNT_RANGE`].
    pub fn change_stage_count(&mut self, delta: isize) {
        if let Some(count) = self.stage_count_after(delta) {
            self.write(MouseCommand::SetStageCount(count));
        }
    }
}
