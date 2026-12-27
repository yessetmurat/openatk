//! Text that is not a setting.

use gpui_kit::{App, Div, ParentElement, SharedString, Styled, div};

use crate::design_system::tokens::{SECONDARY_TEXT, size, space};
use crate::design_system::{Icon, theme};

/// A value that cannot be changed here.
#[must_use]
pub fn muted(text: impl Into<SharedString>, cx: &App) -> Div {
    div().text_color(theme::colors(cx).muted).child(text.into())
}

/// An explanation under a card.
#[must_use]
pub fn footnote(text: impl Into<SharedString>, cx: &App) -> Div {
    muted(text, cx).px(space::L).text_size(SECONDARY_TEXT)
}

/// The line at the bottom of the window that tells what failed.
#[must_use]
pub fn error_line(text: SharedString, cx: &App) -> Div {
    let colors = theme::colors(cx);

    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(space::S)
        .px(space::XXXL)
        .py(space::M)
        .border_t_1()
        .border_color(colors.line)
        .text_color(colors.danger)
        .child(Icon::Warning.draw(size::RAIL_ICON, colors.danger))
        .child(div().min_w_0().child(text))
}
