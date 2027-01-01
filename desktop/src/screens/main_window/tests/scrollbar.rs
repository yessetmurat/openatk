//! The scrollbar of a section that is taller than its place.

use gpui_kit::{Bounds, Pixels, ScrollDelta, point, px};

use super::title_bar::FREE;
use super::*;
use crate::design_system::tokens::space;

/// The first control of the section. It moves with the content.
const CONTENT: &str = "polling";

/// Returns the thumb as it is painted in the last frame, if it is.
fn painted_thumb(window: &Window, cx: &App) -> Option<Bounds<Pixels>> {
    let color = theme::colors(cx).muted.into();
    let scale = window.scale_factor();

    window
        .painted_quads()
        .into_iter()
        .filter(|quad| quad.background == color)
        .map(|quad| quad.bounds.map(|length| px(length.as_f32() / scale)))
        .find(|bounds| bounds.size.width == space::XS && bounds.size.height > size::CONTROL)
}

/// Drags the painted thumb to the height `end`, by a point this far from its right side.
fn pull_thumb(from_side: Pixels, end: Pixels, window: &mut Window, cx: &mut App) {
    let thumb = painted_thumb(window, cx).expect("the thumb is painted");
    let start = point(thumb.right() - from_side, thumb.center().y);

    window.drag(start, point(start.x, end), cx);
}

/// Turns the wheel, which shows the scrollbar, then pulls the thumb down by its right side and up
/// by its left one.
fn assert_thumb_scrolls(decorations: Decorations, cx: &mut TestAppContext) {
    let mut snapshot = sample_snapshot();
    snapshot.stages = stages(&[800; 8]);
    let fixture = Fixture::open(Some(snapshot), cx);
    fixture.decorate(decorations, cx);

    fixture.act(cx, |window, cx| {
        let top = |window: &Window| window.find(CONTENT).bounds().top();

        window.scroll(CONTENT, ScrollDelta::Pixels(point(px(0.), px(-1.))), cx);
        let wheeled = top(window);

        pull_thumb(px(1.), window.viewport_size().height, window, cx);
        let pulled_down = top(window);
        assert!(pulled_down < wheeled);

        pull_thumb(space::XS - px(1.), px(0.), window, cx);
        assert!(top(window) > pulled_down);
    });
}

#[gpui_kit::test]
fn the_thumb_scrolls_the_section(cx: &mut TestAppContext) {
    assert_thumb_scrolls(Decorations::Server, cx);
}

/// The strip lies over the content, and a press on it does not reach the scrollbar.
#[gpui_kit::test]
fn the_thumb_is_free_of_the_strip_that_resizes_the_window(cx: &mut TestAppContext) {
    assert_thumb_scrolls(FREE, cx);
}
