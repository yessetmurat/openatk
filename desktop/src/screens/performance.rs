//! Polling rate and DPI stages.

use gpui_kit::{
    AnyElement, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled,
    Window, div,
};
use openatk_core::device::MouseSnapshot;

use crate::design_system::Icon;
use crate::design_system::components::{
    Picker, PickerOption, card, icon_button, muted, radio, row, section_title,
};
use crate::design_system::tokens::space;
use crate::model::{Field, MouseModel, strings};
use crate::screens::number_field::NumberField;

/// Polling rate and DPI stages. Every control shows the snapshot and only asks the model to write,
/// so a pick is not shown before the mouse confirms it.
pub(super) struct PerformanceView {
    model: Entity<MouseModel>,
    /// One field for each stage the mouse can have.
    stage_fields: Vec<Entity<NumberField>>,
}

impl PerformanceView {
    pub(super) fn new(
        model: Entity<MouseModel>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let stage_fields = (0..*MouseModel::STAGE_COUNT_RANGE.end())
            .map(|index| {
                let model = model.clone();
                let label = strings::stage(index);

                cx.new(|cx| NumberField::new(model, Field::Stage(index), label, None, window, cx))
            })
            .collect();

        cx.observe(&model, |_, _, cx| cx.notify()).detach();

        Self {
            model,
            stage_fields,
        }
    }

    fn polling_row(&self, snapshot: &MouseSnapshot, cx: &App) -> AnyElement {
        let choices = self.model.read(cx).polling_choices();
        let options = choices
            .iter()
            .map(|choice| PickerOption {
                title: strings::hertz(choice.value.hz()).into(),
                is_current: choice.value == snapshot.polling,
                is_enabled: choice.is_selectable,
            })
            .collect();

        let model = self.model.clone();
        let picker = Picker::new(
            "polling",
            strings::POLLING_RATE,
            options,
            move |index, _, cx| {
                model.update(cx, |model, cx| {
                    model.select_polling(choices[index].value);
                    cx.notify();
                });
            },
        );

        row(strings::POLLING_RATE).child(picker).into_any_element()
    }

    fn stage_count_row(&self, snapshot: &MouseSnapshot, cx: &App) -> AnyElement {
        let step = |id, icon, label, delta: isize| {
            let model = self.model.clone();
            let is_possible = model.read(cx).stage_count_after(delta).is_some();

            icon_button(id, icon, label, cx)
                .disabled(!is_possible)
                .on_click(move |_, _, cx| {
                    model.update(cx, |model, cx| {
                        model.change_stage_count(delta);
                        cx.notify();
                    });
                })
        };

        let stepper = div()
            .flex()
            .items_center()
            .gap(space::XXS)
            .child(div().px(space::S).child(snapshot.stages.len().to_string()))
            .child(step("fewer", Icon::Minus, strings::FEWER_STAGES, -1))
            .child(step("more", Icon::Plus, strings::MORE_STAGES, 1));

        row(strings::STAGE_COUNT).child(stepper).into_any_element()
    }

    fn stage_rows(&self, snapshot: &MouseSnapshot, cx: &App) -> Vec<AnyElement> {
        let count = snapshot.stages.len();

        snapshot
            .stages
            .iter()
            .zip(&self.stage_fields)
            .enumerate()
            .map(|(index, (stage, field))| {
                let is_current = index == usize::from(snapshot.current_stage);
                let model = self.model.clone();
                let choice = radio(("stage", index), strings::stage(index), is_current, cx)
                    .set_position(index + 1, count)
                    .on_change(move |_, _, _, cx| {
                        model.update(cx, |model, cx| {
                            model.select_stage(index);
                            cx.notify();
                        });
                    });

                let value = if stage.x == stage.y {
                    field.clone().into_any_element()
                } else {
                    muted(strings::split_dpi(stage), cx).into_any_element()
                };

                row(div().flex_1().child(choice))
                    .child(value)
                    .into_any_element()
            })
            .collect()
    }
}

impl Render for PerformanceView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = div().flex().flex_col().gap(space::L);

        let Some(snapshot) = self.model.read(cx).snapshot() else {
            return page;
        };

        let stages = std::iter::once(self.stage_count_row(snapshot, cx))
            .chain(self.stage_rows(snapshot, cx));

        page.child(card([self.polling_row(snapshot, cx)], cx))
            .child(section_title(strings::DPI_STAGES))
            .child(card(stages, cx))
    }
}
