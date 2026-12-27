//! An entry of the navigation.

use gpui_kit::base::Button;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    App, ElementId, InteractiveElement, ParentElement, Role, Styled, transparent_black,
};

use crate::design_system::tokens::{radius, size, space};
use crate::design_system::{Icon, theme};

/// An entry of the navigation, marked when it is the one shown.
#[must_use]
pub fn rail_item(
    id: impl Into<ElementId>,
    icon: Icon,
    title: &'static str,
    is_selected: bool,
    cx: &App,
) -> Button {
    let colors = theme::colors(cx);
    let (icon_color, title_color) = if is_selected {
        (colors.accent, colors.text)
    } else {
        (colors.muted, colors.muted)
    };

    Button::new(id)
        .role(Role::Tab)
        .accessibility_label(title)
        .selected(is_selected)
        .w_full()
        .p(space::S)
        .gap(space::M)
        .justify_start()
        .rounded(radius::ROW)
        .border_1()
        .border_color(transparent_black())
        .text_color(title_color)
        .when(is_selected, |item| item.bg(colors.hover))
        .hover(move |style| style.bg(colors.hover))
        .focus_visible(move |style| style.border_color(colors.accent))
        .child(icon.draw(size::RAIL_ICON, icon_color))
        .child(title)
}
