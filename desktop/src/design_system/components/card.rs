//! Groups of settings.

use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{AnyElement, App, Div, IntoElement, ParentElement, Styled, div};

use crate::design_system::theme;
use crate::design_system::tokens::{TITLE_WEIGHT, radius, size, space};

/// Rows in one card, with a line between each two.
#[must_use]
pub fn card(rows: impl IntoIterator<Item = AnyElement>, cx: &App) -> Div {
    let colors = theme::colors(cx);

    let rows = rows.into_iter().enumerate().map(|(index, row)| {
        div()
            .when(index > 0, |separated| {
                separated.border_t_1().border_color(colors.line)
            })
            .child(row)
    });

    div()
        .flex()
        .flex_col()
        .px(space::L)
        .rounded(radius::CARD)
        .border_1()
        .border_color(colors.line)
        .bg(colors.card)
        .children(rows)
}

/// A setting: its label, text or a control, on the left; add its control as the next child.
#[must_use]
pub fn row(label: impl IntoElement) -> Div {
    div()
        .min_h(size::ROW)
        .flex()
        .items_center()
        .justify_between()
        .gap(space::S)
        .child(label)
}

/// The title over a card.
#[must_use]
pub fn section_title(title: &'static str) -> Div {
    div()
        .px(space::L)
        .pt(space::S)
        .font_weight(TITLE_WEIGHT)
        .child(title)
}
