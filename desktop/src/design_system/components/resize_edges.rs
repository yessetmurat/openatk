//! The edges by which a window without the desktop's own frame is resized.

use gpui_kit::{
    CursorStyle, Decorations, Div, InteractiveElement, MouseButton, ResizeEdge, Styled, Window, div,
};

use crate::design_system::tokens::space;

/// Invisible strips along the sides and in the corners of the window, to lay over its content.
/// There are none where the desktop has its own frame, or where it holds a side in place.
#[must_use]
pub fn resize_edges(window: &Window) -> Vec<Div> {
    free_edges(window.window_decorations())
        .into_iter()
        .map(strip)
        .collect()
}

/// Returns the edges that the user can pull. A maximized window counts as tiled on every side.
fn free_edges(decorations: Decorations) -> Vec<ResizeEdge> {
    let Decorations::Client { tiling } = decorations else {
        return Vec::new();
    };

    // The corners come last, so that they lie over the ends of the sides.
    [
        (ResizeEdge::Top, tiling.top),
        (ResizeEdge::Bottom, tiling.bottom),
        (ResizeEdge::Left, tiling.left),
        (ResizeEdge::Right, tiling.right),
        (ResizeEdge::TopLeft, tiling.top || tiling.left),
        (ResizeEdge::TopRight, tiling.top || tiling.right),
        (ResizeEdge::BottomLeft, tiling.bottom || tiling.left),
        (ResizeEdge::BottomRight, tiling.bottom || tiling.right),
    ]
    .into_iter()
    .filter_map(|(edge, is_tiled)| (!is_tiled).then_some(edge))
    .collect()
}

fn strip(edge: ResizeEdge) -> Div {
    let strip = div()
        .absolute()
        .block_mouse_except_scroll()
        .cursor(cursor(edge))
        .on_mouse_down(MouseButton::Left, move |_, window, _| {
            window.start_window_resize(edge);
        });

    match edge {
        ResizeEdge::Top => strip.top_0().left_0().w_full().h(space::XS),
        ResizeEdge::Bottom => strip.bottom_0().left_0().w_full().h(space::XS),
        ResizeEdge::Left => strip.top_0().left_0().h_full().w(space::XS),
        ResizeEdge::Right => strip.top_0().right_0().h_full().w(space::XS),
        ResizeEdge::TopLeft => strip.top_0().left_0().size(space::XS),
        ResizeEdge::TopRight => strip.top_0().right_0().size(space::XS),
        ResizeEdge::BottomLeft => strip.bottom_0().left_0().size(space::XS),
        ResizeEdge::BottomRight => strip.bottom_0().right_0().size(space::XS),
    }
}

fn cursor(edge: ResizeEdge) -> CursorStyle {
    match edge {
        ResizeEdge::Top | ResizeEdge::Bottom => CursorStyle::ResizeUpDown,
        ResizeEdge::Left | ResizeEdge::Right => CursorStyle::ResizeLeftRight,
        ResizeEdge::TopLeft | ResizeEdge::BottomRight => CursorStyle::ResizeUpLeftDownRight,
        ResizeEdge::TopRight | ResizeEdge::BottomLeft => CursorStyle::ResizeUpRightDownLeft,
    }
}

#[cfg(test)]
mod tests;
