//! Content that scrolls when it is taller than its place.

use gpui_kit::base::Scrollbar;
use gpui_kit::{
    App, Div, ElementId, InteractiveElement, IntoElement, ParentElement, ScrollHandle,
    StatefulInteractiveElement, Styled, div,
};

use crate::design_system::theme;
use crate::design_system::tokens::{size, space};

/// Fills its place with `content`, which scrolls with `handle`, and a scrollbar over it.
#[must_use]
pub fn scroll_area(
    id: impl Into<ElementId>,
    handle: &ScrollHandle,
    content: impl IntoElement,
    cx: &App,
) -> Div {
    let thumb = theme::colors(cx).muted;

    let scrollbar = Scrollbar::vertical(handle)
        .viewport_from_layout()
        .styles(|styles| {
            styles.thumb(|style| {
                style
                    .bg(thumb)
                    .width(space::XS)
                    // As far from the edge as the strips that resize the window are wide.
                    .inset(space::XS)
                    .radius(size::SCROLLBAR / 2.)
            })
        });

    div()
        .relative()
        .flex_1()
        .min_h_0()
        .child(
            div()
                .id(id)
                .size_full()
                .overflow_y_scroll()
                .track_scroll(handle)
                .child(content),
        )
        // Without a place of its own the scrollbar would lie below the content, out of sight.
        .child(div().absolute().inset_0().child(scrollbar))
}
