//! The edge of a window that the desktop gives none.

use gpui_kit::base::TestSupportExt;
use gpui_kit::{App, Decorations, InteractiveElement, IntoElement, Styled, Window, div};

use crate::design_system::theme;

/// A thin line around the window, to lay over its content without moving it. There is none where
/// the desktop has its own frame, or while the window is tiled or maximized.
#[must_use]
pub fn window_outline(window: &Window, cx: &App) -> Option<impl IntoElement + use<>> {
    let is_free = match window.window_decorations() {
        Decorations::Server => false,
        Decorations::Client { tiling } => !tiling.is_tiled(),
    };
    let line = theme::colors(cx).line;

    is_free.then(|| {
        div()
            .id("window-outline")
            .absolute()
            .inset_0()
            .border_1()
            .border_color(line)
            .test_support()
    })
}
