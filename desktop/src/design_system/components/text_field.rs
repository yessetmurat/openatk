//! A short text field.

use gpui_kit::base::input::{InputBase, InputState};
use gpui_kit::{
    App, ElementId, Entity, Focusable, ParentElement, SharedString, Styled, Window, div,
};

use crate::design_system::theme;
use crate::design_system::tokens::{radius, size, space};

/// The field that edits `state`, with an optional unit inside its edge.
#[must_use]
pub fn text_field(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    state: &Entity<InputState>,
    unit: Option<&'static str>,
    window: &Window,
    cx: &App,
) -> InputBase {
    let colors = theme::colors(cx);
    let is_focused = state.focus_handle(cx).is_focused(window);

    InputBase::new(id)
        .semantic_owner(state.entity_id())
        .accessibility_label(label)
        .focused(is_focused)
        .w(size::NUMBER_FIELD)
        .h(size::CONTROL)
        .px(space::S)
        .flex()
        .flex_none()
        .items_center()
        .rounded(radius::ROW)
        .border_1()
        .border_color(if is_focused {
            colors.accent
        } else {
            colors.line
        })
        .bg(colors.background)
        .child(div().flex_1().min_w_0().child(state.clone()))
        .children(unit.map(|unit| div().text_color(colors.muted).child(unit)))
}
