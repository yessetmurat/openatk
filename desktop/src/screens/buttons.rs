//! The actions of the mouse's buttons.

use std::any::Any;
use std::io;
use std::rc::Rc;

use async_channel::{Receiver, Sender};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AnyElement, App, Context, Entity, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    Render, Styled, Subscription, Task, Window, div,
};
use openatk_core::settings::{Button, ButtonAction};

use crate::design_system::components::{
    Picker, PickerOption, Warning, card, muted, row, text_button, warning_dialog,
};
use crate::design_system::theme;
use crate::design_system::tokens::space;
use crate::model::{AppSettings, ButtonChange, MouseModel, strings};
use crate::platform::CaptureEvent;

/// Takes the keyboard from the system until the value is dropped, as
/// [`KeyCapture::start`](crate::platform::KeyCapture::start) does. The tests have no keyboard.
pub(super) type TakeKeyboard =
    Rc<dyn Fn(&Window, Sender<CaptureEvent>) -> io::Result<Box<dyn Any>>>;

/// What is there while the model captures a key.
struct Capture {
    _keyboard: Box<dyn Any>,
    /// Keeps the keys from the window, which can get them as well.
    _keystrokes: Subscription,
    _events: Task<()>,
}

/// One row per button. A change that would leave no left-click button asks first.
pub(super) struct ButtonsView {
    model: Entity<MouseModel>,
    settings: Entity<AppSettings>,
    dialog_focus: FocusHandle,
    /// Open while the model captures a key.
    capture: Option<Capture>,
    take_keyboard: TakeKeyboard,
}

impl ButtonsView {
    pub(super) fn new(
        model: Entity<MouseModel>,
        settings: Entity<AppSettings>,
        take_keyboard: TakeKeyboard,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe_in(&model, window, Self::model_changed).detach();

        Self {
            model,
            settings,
            dialog_focus: cx.focus_handle(),
            capture: None,
            take_keyboard,
        }
    }

    fn update_model(&self, cx: &mut App, change: impl FnOnce(&mut MouseModel)) {
        self.model.update(cx, |model, cx| {
            change(model);
            cx.notify();
        });
    }

    /// Takes the keyboard exactly while the model captures a key, and gives it to the warning when
    /// one opens.
    fn model_changed(
        &mut self,
        model: Entity<MouseModel>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (captures, asks) = {
            let model = model.read(cx);

            (
                model.capture_button().is_some(),
                model.confirmation().is_some(),
            )
        };

        if !captures {
            self.capture = None;
        } else if self.capture.is_none() {
            self.open_capture(window, cx);
        }

        if asks && !self.dialog_focus.contains_focused(window, cx) {
            self.dialog_focus.focus(window, cx);
        }

        cx.notify();
    }

    fn open_capture(&mut self, window: &Window, cx: &mut Context<Self>) {
        let (sender, events) = async_channel::unbounded();

        let failure = match (self.take_keyboard)(window, sender) {
            Ok(keyboard) => {
                self.capture = Some(Capture {
                    _keyboard: keyboard,
                    _keystrokes: cx.intercept_keystrokes(|_, _, cx| cx.stop_propagation()),
                    _events: Self::follow_capture(events, cx),
                });

                None
            }
            Err(error) => {
                self.update_model(cx, MouseModel::cancel_capture);

                Some(strings::key_capture_failed(&error.to_string()))
            }
        };

        self.settings.update(cx, |settings, cx| {
            settings.set_capture_failure(failure);
            cx.notify();
        });
    }

    /// Hands what happens in one capture to the model, until it ends or the task is dropped.
    fn follow_capture(events: Receiver<CaptureEvent>, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            loop {
                // A reader that fails closes the channel without a word.
                let event = events.recv().await.unwrap_or(CaptureEvent::Ended);
                let handled = this.update(cx, |this, cx| {
                    this.update_model(cx, |model| match event {
                        CaptureEvent::Press(press) => {
                            model.capture_key(press.usage, press.modifiers);
                        }
                        CaptureEvent::Ended => model.cancel_capture(),
                    });
                });

                if handled.is_err() || event == CaptureEvent::Ended {
                    return;
                }
            }
        })
    }

    fn button_row(&self, button: Button, action: ButtonAction, cx: &App) -> AnyElement {
        let row = row(strings::button(button));

        if !action.is_editable() {
            return row
                .child(muted(strings::action(action), cx))
                .into_any_element();
        }

        let controls = div()
            .flex()
            .items_center()
            .gap(space::S)
            .children(self.shortcut_detail(button, action, cx))
            .child(self.action_picker(button, action, cx));

        row.child(controls).into_any_element()
    }

    /// The key prompt during a capture, or the stored shortcut and the way to change it.
    fn shortcut_detail(
        &self,
        button: Button,
        action: ButtonAction,
        cx: &App,
    ) -> Option<AnyElement> {
        let model = self.model.read(cx);

        if model.capture_button() == Some(button) {
            let refusal = model
                .capture_message()
                .map(|message| div().text_color(theme::colors(cx).danger).child(message));

            let prompt = div()
                .flex()
                .flex_col()
                .items_end()
                .child(strings::PRESS_KEY)
                .children(refusal);

            return Some(prompt.into_any_element());
        }

        if action != ButtonAction::Shortcut {
            return None;
        }

        let model_entity = self.model.clone();
        let change =
            text_button("change-key", strings::CHANGE_KEY, cx).on_click(move |_, _, cx| {
                model_entity.update(cx, |model, cx| {
                    model.begin_capture(button);
                    cx.notify();
                });
            });

        let detail = div()
            .id(strings::button(button))
            .flex()
            .items_center()
            .gap(space::S)
            .child(muted(model.shortcut_text(button), cx))
            .child(change);

        Some(detail.into_any_element())
    }

    fn action_picker(&self, button: Button, current: ButtonAction, cx: &App) -> Picker {
        let actions = self.model.read(cx).action_choices();
        let options = actions
            .iter()
            .map(|&action| PickerOption {
                title: strings::action(action).into(),
                is_current: action == current,
                is_enabled: true,
            })
            .collect();

        let label = strings::button(button);
        let model = self.model.clone();

        Picker::new(label, label, options, move |index, _, cx| {
            model.update(cx, |model, cx| {
                match actions[index] {
                    ButtonAction::Shortcut => model.begin_capture(button),
                    action => model.request(button, ButtonChange::Action(action)),
                }

                cx.notify();
            });
        })
    }

    fn left_click_warning(&self, cx: &mut App) -> impl IntoElement + use<> {
        let warning = Warning {
            title: strings::LOSES_PRIMARY_CLICK_TITLE,
            message: strings::LOSES_PRIMARY_CLICK_MESSAGE,
            confirm: strings::CHANGE_ANYWAY,
            cancel: strings::CANCEL,
        };
        let (confirmed, cancelled) = (self.model.clone(), self.model.clone());

        warning_dialog(
            warning,
            &self.dialog_focus,
            move |_, cx| {
                confirmed.update(cx, |model, cx| {
                    model.confirm();
                    cx.notify();
                });
            },
            move |_, cx| {
                cancelled.update(cx, |model, cx| {
                    model.cancel_confirmation();
                    cx.notify();
                });
            },
            cx,
        )
    }
}

impl Render for ButtonsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = div();
        let model = self.model.read(cx);

        let Some(snapshot) = model.snapshot() else {
            return page;
        };

        let asks = model.confirmation().is_some();
        let rows: Vec<AnyElement> = snapshot
            .buttons
            .iter()
            .map(|&(button, action)| self.button_row(button, action, cx))
            .collect();

        page.child(card(rows, cx))
            .when(asks, |page| page.child(self.left_click_warning(cx)))
    }
}
