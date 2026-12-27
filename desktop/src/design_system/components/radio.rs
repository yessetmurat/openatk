//! A radio button.

use gpui_kit::base::Radio;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{App, ElementId, InteractiveElement, ParentElement, SharedString, Styled, div};

use crate::design_system::theme;
use crate::design_system::tokens::{size, space};

/// A radio button with its label.
#[must_use]
pub fn radio(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    is_chosen: bool,
    cx: &App,
) -> Radio {
    let colors = theme::colors(cx);
    let label = label.into();

    let dot = div().size(space::XS).rounded_full().bg(colors.on_fill);

    let mark = div()
        .size(size::RADIO)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(if is_chosen {
            colors.accent
        } else {
            colors.muted
        })
        .when(is_chosen, |mark| mark.bg(colors.accent).child(dot));

    Radio::new(id)
        .checked(is_chosen)
        .accessibility_label(label.clone())
        .h_full()
        .flex()
        .items_center()
        .gap(space::S)
        .cursor_pointer()
        .focus_visible(move |style| style.text_color(colors.accent))
        .child(mark)
        .child(label)
}
