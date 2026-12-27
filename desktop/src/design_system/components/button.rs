//! Buttons.

use gpui_kit::base::Button;
use gpui_kit::{
    App, ElementId, Hsla, InteractiveElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, transparent_black,
};

use crate::design_system::tokens::{radius, size, space};
use crate::design_system::{Icon, theme};

const DISABLED_OPACITY: f32 = 0.4;
const PRESSED_OPACITY: f32 = 0.8;

/// A quiet action: text that gets a background under the pointer.
#[must_use]
pub fn text_button(id: impl Into<ElementId>, label: &'static str, cx: &App) -> Button {
    let colors = theme::colors(cx);

    base(id, label, cx)
        .px(space::M)
        .border_color(colors.line)
        .hover(move |style| style.bg(colors.hover))
        .child(label)
}

/// An action that can do harm.
#[must_use]
pub fn danger_button(id: impl Into<ElementId>, label: &'static str, cx: &App) -> Button {
    let colors = theme::colors(cx);

    base(id, label, cx)
        .px(space::M)
        .bg(colors.danger_fill)
        .text_color(colors.on_fill)
        .child(label)
}

/// A square button that shows an icon; `label` names it for assistive technology.
#[must_use]
pub fn icon_button(
    id: impl Into<ElementId>,
    icon: Icon,
    label: impl Into<SharedString>,
    cx: &App,
) -> Button {
    let colors = theme::colors(cx);

    base(id, label, cx)
        .w(size::CONTROL)
        .hover(move |style| style.bg(colors.hover))
        .child(icon.draw(size::BUTTON_ICON, colors.muted))
}

fn base(id: impl Into<ElementId>, label: impl Into<SharedString>, cx: &App) -> Button {
    let colors = theme::colors(cx);

    Button::new(id)
        .accessibility_label(label)
        .h(size::CONTROL)
        .flex_none()
        .rounded(radius::ROW)
        .border_1()
        .border_color(no_color())
        .text_color(colors.text)
        .focus_visible(move |style| style.border_color(colors.accent))
        .active(|style| style.opacity(PRESSED_OPACITY))
        .styles(|styles| styles.disabled(|style| style.opacity(DISABLED_OPACITY)))
}

/// The edge of a control at rest: there, so the focus edge does not move it, but not seen.
fn no_color() -> Hsla {
    transparent_black()
}
