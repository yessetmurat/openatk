//! The title bar of a window that the desktop gives none.

use std::mem;

use gpui_kit::base::{InteractiveElementExt, TestSupportExt};
use gpui_kit::{App, Div, InteractiveElement, MouseButton, ParentElement, Styled, Window, div};

use crate::design_system::components::icon_button;
use crate::design_system::tokens::{TITLE_WEIGHT, size, space};
use crate::design_system::{Icon, theme};

/// The `title` in the middle of the window, and a button named `close_label` that closes it. The
/// bar moves the window when it is dragged, maximizes and restores it with a double click, and
/// opens the desktop's menu for the window with a right click.
#[must_use]
pub fn title_bar(
    title: &'static str,
    close_label: &'static str,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let colors = theme::colors(cx);
    // Whether the last press was on the bar: a drag that began elsewhere must not move the window.
    let is_pressed = window.use_keyed_state("title-bar-press", cx, |_, _| false);
    let (pressed, pressed_elsewhere) = (is_pressed.clone(), is_pressed.clone());

    let drag_area = div()
        .id("title-bar")
        .flex_1()
        .h_full()
        // As wide as the button on the other side, so the title is in the middle of the window.
        .pl(size::CONTROL)
        .flex()
        .items_center()
        .justify_center()
        .font_weight(TITLE_WEIGHT)
        .child(title)
        .on_mouse_down(MouseButton::Left, move |_, _, cx| pressed.write(cx, true))
        .on_mouse_down_out(move |_, _, cx| pressed_elsewhere.write(cx, false))
        .on_mouse_move(move |event, window, cx| {
            let was_pressed = is_pressed.update(cx, |is_pressed, _| mem::take(is_pressed));

            if was_pressed && event.dragging() {
                window.start_window_move();
            }
        })
        .on_double_click(|_, window, _| window.zoom_window())
        .on_mouse_down(MouseButton::Right, |event, window, _| {
            window.show_window_menu(event.position);
        })
        .test_support();

    div()
        .h(size::HEADER)
        .flex()
        .flex_none()
        .items_center()
        .px(space::M)
        .border_b_1()
        .border_color(colors.line)
        .bg(colors.rail)
        .child(drag_area)
        .child(
            icon_button("close", Icon::Close, close_label, cx)
                .on_click(|_, window, _| window.remove_window()),
        )
}
