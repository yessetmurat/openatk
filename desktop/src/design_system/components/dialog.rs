//! A question that must be answered before anything else.

use gpui_kit::base::AlertDialog;
use gpui_kit::{App, FocusHandle, InteractiveElement, ParentElement, Styled, Window, div};

use crate::design_system::components::{danger_button, text_button};
use crate::design_system::theme;
use crate::design_system::tokens::{TITLE_WEIGHT, radius, size, space};

/// The words of a warning.
#[derive(Debug, Clone, Copy)]
pub struct Warning {
    /// What will happen.
    pub title: &'static str,
    /// Why that can hurt.
    pub message: &'static str,
    /// The button that goes on.
    pub confirm: &'static str,
    /// The button that goes back.
    pub cancel: &'static str,
}

/// A warning over the window. Escape cancels; only a press of its button confirms.
#[must_use]
pub fn warning_dialog(
    warning: Warning,
    focus: &FocusHandle,
    on_confirm: impl Fn(&mut Window, &mut App) + 'static,
    on_cancel: impl Fn(&mut Window, &mut App) + Clone + 'static,
    cx: &mut App,
) -> AlertDialog {
    let colors = theme::colors(cx);
    let on_cancel_press = on_cancel.clone();

    let actions = div()
        .flex()
        .justify_end()
        .gap(space::S)
        .child(
            text_button("cancel", warning.cancel, cx)
                .on_click(move |_, window, cx| on_cancel_press(window, cx)),
        )
        .child(
            danger_button("confirm", warning.confirm, cx)
                .on_click(move |_, window, cx| on_confirm(window, cx)),
        );

    let popup = div()
        .occlude()
        .w(size::DIALOG)
        .p(space::XXXL)
        .flex()
        .flex_col()
        .gap(space::L)
        .rounded(radius::SHEET)
        .border_1()
        .border_color(colors.line)
        .bg(colors.card)
        .child(div().font_weight(TITLE_WEIGHT).child(warning.title))
        .child(div().text_color(colors.muted).child(warning.message))
        .child(actions);

    AlertDialog::new(cx)
        .open(true)
        .focus_handle(focus.clone())
        .accessibility_label(warning.title)
        .accessibility_description(warning.message)
        .backdrop(div().size_full().bg(colors.scrim))
        .popup(popup)
        // Return alone must not go through with something that can hurt.
        .on_ok(|_, _, _| false)
        .on_cancel(move |_, window, cx| {
            on_cancel(window, cx);

            false
        })
}
