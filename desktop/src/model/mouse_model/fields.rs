//! Numeric fields: typed text and the write it makes.

use openatk_core::device::MouseCommand;
use openatk_core::settings::DpiStage;

use crate::model::field_draft::FieldDraft;
use crate::model::{Field, MouseModel};

impl MouseModel {
    /// Returns the text of `field`: what is being typed there, else the mouse's value.
    #[must_use]
    pub fn field_text(&self, field: Field) -> String {
        if let Some(draft) = self.draft.as_ref().filter(|draft| draft.field == field) {
            return draft.text.clone();
        }

        let Some(snapshot) = &self.snapshot else {
            return String::new();
        };

        match field {
            Field::Stage(index) => snapshot
                .stages
                .get(index)
                .map_or_else(String::new, |stage| stage.x.to_string()),
            Field::Angle => snapshot
                .angle
                .and_then(|angle| angle.degrees)
                .map_or_else(String::new, |degrees| degrees.to_string()),
        }
    }

    /// Records text typed into `field`.
    ///
    /// Ignored while a write is in flight. Text the field already shows is not an edit. A real edit
    /// in another field commits the live draft first; if that starts a write, this edit is dropped
    /// like any other edit while a write is in flight.
    pub fn edit_field(&mut self, field: Field, text: &str) {
        if self.is_pending || text == self.field_text(field) {
            return;
        }

        let other_field = self
            .draft
            .as_ref()
            .map(|draft| draft.field)
            .filter(|&other| other != field);

        if let Some(other_field) = other_field {
            self.commit_field(other_field);
        }

        if self.is_pending {
            return;
        }

        self.draft = Some(FieldDraft {
            field,
            text: text.to_owned(),
            is_sent: false,
        });
    }

    /// Drops the typed text, so the field shows the mouse's value again. A draft whose write is in
    /// flight stays until the mouse answers.
    pub fn discard_field_edit(&mut self) {
        self.draft = self.draft.take().filter(|draft| draft.is_sent);
    }

    /// Writes the text typed for `field`. The text stays shown until the mouse answers a write;
    /// without a write it is dropped.
    ///
    /// Sends nothing when nothing was typed for this field, or when the text does not make a write.
    pub fn commit_field(&mut self, field: Field) {
        let Some(draft) = self
            .draft
            .take_if(|draft| draft.field == field && !draft.is_sent)
        else {
            return;
        };

        let Some(command) = self.command_for(&draft) else {
            return;
        };

        self.write(command);

        if self.is_pending {
            self.draft = Some(FieldDraft {
                is_sent: true,
                ..draft
            });
        }
    }

    fn command_for(&self, draft: &FieldDraft) -> Option<MouseCommand> {
        match draft.field {
            Field::Stage(index) => self.stage_command(index, &draft.text),
            Field::Angle => self.angle_command(&draft.text),
        }
    }

    /// Returns the write for text typed for the stage at `index`, snapped to the sensor's grid, or
    /// `None` when the text is not a number or snaps to the shown value, or when the stage has
    /// different X and Y values, which this app shows read-only.
    fn stage_command(&self, index: usize, text: &str) -> Option<MouseCommand> {
        let snapshot = self.snapshot.as_ref()?;
        let stage = snapshot.stages.get(index)?;

        if stage.x != stage.y || text == stage.x.to_string() {
            return None;
        }

        let typed: u32 = text.trim().parse().ok()?;
        let dpi = snapshot.nearest_valid_dpi(typed);

        if dpi == stage.x {
            return None;
        }

        Some(MouseCommand::SetStageDpi(
            u8::try_from(index).ok()?,
            DpiStage { x: dpi, y: dpi },
        ))
    }

    /// Returns the write for text typed into the angle field, or `None` when the text is not a whole
    /// number in the mouse's range, or is the shown value.
    fn angle_command(&self, text: &str) -> Option<MouseCommand> {
        let snapshot = self.snapshot.as_ref()?;
        let shown = snapshot.angle?.degrees?;
        let typed: i8 = text.trim().parse().ok()?;

        (typed != shown && snapshot.angle_range().contains(&typed))
            .then_some(MouseCommand::SetAngle(typed))
    }
}
