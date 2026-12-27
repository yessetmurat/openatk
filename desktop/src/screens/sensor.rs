//! The sensor settings.

use gpui_kit::{
    AnyElement, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled,
    Window, div,
};
use openatk_core::device::AngleValue;

use crate::design_system::components::{Picker, PickerOption, card, footnote, muted, row, switch};
use crate::design_system::tokens::space;
use crate::model::{Field, MouseModel, PickerChoice, strings};
use crate::screens::number_field::NumberField;

/// The sensor settings. A setting the mouse did not report shows as unknown, with no control.
pub(super) struct SensorView {
    model: Entity<MouseModel>,
    angle_field: Entity<NumberField>,
}

impl SensorView {
    pub(super) fn new(
        model: Entity<MouseModel>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let field_model = model.clone();
        let angle_field = cx.new(|cx| {
            NumberField::new(
                field_model,
                Field::Angle,
                strings::ANGLE,
                Some(strings::DEGREE_SIGN),
                window,
                cx,
            )
        });

        cx.observe(&model, |_, _, cx| cx.notify()).detach();

        Self { model, angle_field }
    }

    fn picker_row<T: Copy + PartialEq + 'static>(
        &self,
        label: &'static str,
        current: Option<T>,
        choices: Vec<PickerChoice<T>>,
        text: fn(T) -> String,
        select: fn(&mut MouseModel, T),
        cx: &App,
    ) -> AnyElement {
        if current.is_none() {
            return unknown_row(label, cx);
        }

        let options = choices
            .iter()
            .map(|choice| PickerOption {
                title: text(choice.value).into(),
                is_current: Some(choice.value) == current,
                is_enabled: choice.is_selectable,
            })
            .collect();

        let model = self.model.clone();
        let picker = Picker::new(label, label, options, move |index, _, cx| {
            model.update(cx, |model, cx| {
                select(model, choices[index].value);
                cx.notify();
            });
        });

        row(label).child(picker).into_any_element()
    }

    fn switch_row(
        &self,
        label: &'static str,
        current: Option<bool>,
        select: fn(&mut MouseModel, bool),
        cx: &App,
    ) -> AnyElement {
        let Some(is_on) = current else {
            return unknown_row(label, cx);
        };

        row(label)
            .child(self.switch(label, is_on, select, cx))
            .into_any_element()
    }

    fn switch(
        &self,
        label: &'static str,
        is_on: bool,
        select: fn(&mut MouseModel, bool),
        cx: &App,
    ) -> impl IntoElement + use<> {
        let model = self.model.clone();

        switch(label, label, is_on, cx).on_change(move |is_on, _, _, cx| {
            model.update(cx, |model, cx| {
                select(model, is_on);
                cx.notify();
            });
        })
    }

    /// The value and its switch side by side: an angle has no effect while the switch is off.
    fn angle_row(&self, angle: AngleValue, cx: &App) -> AnyElement {
        let field = angle.degrees.map(|_| self.angle_field.clone());
        let switch = angle
            .enabled
            .map(|is_on| self.switch(strings::ANGLE, is_on, MouseModel::select_angle_enabled, cx));
        let unknown = (field.is_none() || switch.is_none()).then(|| muted(strings::UNKNOWN, cx));

        let controls = div()
            .flex()
            .items_center()
            .gap(space::S)
            .children(field)
            .children(switch)
            .children(unknown);

        row(strings::ANGLE).child(controls).into_any_element()
    }
}

fn unknown_row(label: &'static str, cx: &App) -> AnyElement {
    row(label)
        .child(muted(strings::UNKNOWN, cx))
        .into_any_element()
}

impl Render for SensorView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = div().flex().flex_col().gap(space::L);
        let model = self.model.read(cx);

        let Some(snapshot) = model.snapshot() else {
            return page;
        };

        let click_rows = [
            self.picker_row(
                strings::LIFT_OFF,
                snapshot.lift_off_tenths,
                model.lift_off_choices(),
                strings::lift_off_height,
                MouseModel::select_lift_off,
                cx,
            ),
            self.picker_row(
                strings::DEBOUNCE,
                snapshot.debounce_ms,
                model.debounce_choices(),
                strings::milliseconds,
                MouseModel::select_debounce,
                cx,
            ),
        ];

        let motion_rows = [
            Some(self.switch_row(
                strings::MOTION_SYNC,
                snapshot.motion_sync,
                MouseModel::select_motion_sync,
                cx,
            )),
            Some(self.switch_row(
                strings::LINEAR_CORRECTION,
                snapshot.linear_correction,
                MouseModel::select_linear_correction,
                cx,
            )),
            Some(self.switch_row(
                strings::RIPPLE_CONTROL,
                snapshot.ripple_control,
                MouseModel::select_ripple_control,
                cx,
            )),
            snapshot.angle.map(|angle| self.angle_row(angle, cx)),
            Some(self.picker_row(
                strings::SLEEP_TIMER,
                snapshot.sleep_seconds,
                model.sleep_choices(),
                strings::sleep_time,
                MouseModel::select_sleep,
                cx,
            )),
            Some(self.switch_row(
                strings::FAR_DISTANCE,
                snapshot.far_distance,
                MouseModel::select_far_distance,
                cx,
            )),
        ];

        let warning = model
            .shows_debounce_warning()
            .then(|| footnote(strings::DEBOUNCE_WARNING, cx));

        page.child(card(click_rows, cx))
            .children(warning)
            .child(card(motion_rows.into_iter().flatten(), cx))
    }
}
