//! A numeric field of the mouse.

use gpui_kit::base::input::{InputEvent, InputState};
use gpui_kit::{
    AppContext, Context, Entity, Focusable, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Render, SharedString, Subscription, TextAlign, Window, div,
};

use crate::design_system::components::text_field;
use crate::model::{Field, MouseModel};

/// A numeric field. The typed text lives in the model, which drops it on every snapshot, failure
/// and write; this view only brings the text on screen in line with it.
pub(super) struct NumberField {
    model: Entity<MouseModel>,
    field: Field,
    label: SharedString,
    unit: Option<&'static str>,
    input: Entity<InputState>,
    _subscriptions: [Subscription; 2],
}

impl NumberField {
    /// A field for `field` of the mouse, named `label` for assistive technology.
    pub(super) fn new(
        model: Entity<MouseModel>,
        field: Field,
        label: impl Into<SharedString>,
        unit: Option<&'static str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let text = model.read(cx).field_text(field);
        let input = cx.new(|cx| {
            let mut input = InputState::new(window, cx);
            input.set_text_align(TextAlign::Right, cx);
            input.set_value(text, window, cx);

            input
        });

        let subscriptions = [
            cx.subscribe_in(
                &input,
                window,
                |this, input, event, window, cx| match event {
                    InputEvent::Change => {
                        let text = input.read(cx).value();

                        this.update_model(cx, |model, field| model.edit_field(field, &text));
                    }
                    InputEvent::PressEnter { .. } => {
                        this.update_model(cx, MouseModel::commit_field);
                    }
                    // The field also reports this when another app comes to the front. It keeps the
                    // keyboard focus then, and the user is not done with it.
                    InputEvent::Blur if !input.focus_handle(cx).is_focused(window) => {
                        this.update_model(cx, MouseModel::commit_field);
                    }
                    InputEvent::Blur | InputEvent::Focus => {}
                },
            ),
            cx.observe_in(&model, window, Self::show_model_text),
        ];

        Self {
            model,
            field,
            label: label.into(),
            unit,
            input,
            _subscriptions: subscriptions,
        }
    }

    fn update_model(&self, cx: &mut Context<Self>, change: impl FnOnce(&mut MouseModel, Field)) {
        self.model.update(cx, |model, cx| {
            change(model, self.field);
            cx.notify();
        });
    }

    /// Replaces the text on screen when the model holds another one, as after an edit it ignored.
    fn show_model_text(
        &mut self,
        model: Entity<MouseModel>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = model.read(cx).field_text(self.field);

        if self.input.read(cx).value() != text {
            self.input
                .update(cx, |input, cx| input.set_value(text, window, cx));
        }
    }
}

impl Render for NumberField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" {
                    this.update_model(cx, |model, _| model.discard_field_edit());
                }
            }))
            .child(text_field(
                self.label.clone(),
                self.label.clone(),
                &self.input,
                self.unit,
                window,
                cx,
            ))
    }
}

#[cfg(test)]
mod tests;
