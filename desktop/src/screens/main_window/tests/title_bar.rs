//! The window where the desktop leaves the title bar to the app.

use gpui_kit::test::ElementSnapshot;
use gpui_kit::{Bounds, Decorations, Pixels, Point, Tiling, point, px};

use super::*;

/// The identifier of the bar's drag area.
const BAR: &str = "title-bar";
/// The identifier of the line around the window.
const OUTLINE: &str = "window-outline";

/// A window that the desktop gives no frame and holds on no side.
pub(super) const FREE: Decorations = Decorations::Client {
    tiling: Tiling {
        top: false,
        left: false,
        right: false,
        bottom: false,
    },
};

impl Fixture {
    /// Opens the window on a desktop that leaves the title bar to the app.
    fn open_undecorated(tiling: Tiling, cx: &mut TestAppContext) -> Self {
        let fixture = Self::open(None, cx);
        fixture.decorate(Decorations::Client { tiling }, cx);

        fixture
    }

    /// Makes the desktop answer who draws the title bar.
    pub(super) fn decorate(&self, decorations: Decorations, cx: &mut TestAppContext) {
        cx.simulate_window_decorations_change(self.window, decorations);
        cx.run_until_parked();
    }

    fn has_bar(&self, cx: &mut TestAppContext) -> bool {
        self.find(BAR, cx).is_some()
    }

    fn find(&self, id: &'static str, cx: &mut TestAppContext) -> Option<ElementSnapshot> {
        cx.update_window(self.window, |_, window, cx| {
            window.render_frame(cx);

            window.try_find(id)
        })
        .unwrap()
    }

    /// Returns the place that the window draws in.
    fn viewport(&self, cx: &mut TestAppContext) -> Bounds<Pixels> {
        cx.update_window(self.window, |_, window, _| Bounds {
            origin: Point::default(),
            size: window.viewport_size(),
        })
        .unwrap()
    }
}

#[gpui_kit::test]
fn the_bar_follows_the_desktop(cx: &mut TestAppContext) {
    let fixture = Fixture::open(None, cx);
    assert!(!fixture.has_bar(cx));

    fixture.decorate(FREE, cx);
    assert!(fixture.has_bar(cx));

    fixture.decorate(Decorations::Server, cx);
    assert!(!fixture.has_bar(cx));
}

#[gpui_kit::test]
fn the_bar_closes_the_window(cx: &mut TestAppContext) {
    let fixture = Fixture::open_undecorated(Tiling::default(), cx);

    // The corner of the button that is nearest to the edges of the window.
    fixture.act(cx, |window, cx| {
        let close = window.find_by_label(strings::CLOSE);
        let corner = point(close.bounds().size.width - px(1.), px(1.));

        window.click_at("close", corner, cx);
    });

    assert!(cx.windows().is_empty());
}

#[gpui_kit::test]
fn a_line_runs_around_a_window_without_a_frame(cx: &mut TestAppContext) {
    let fixture = Fixture::open(None, cx);
    assert!(fixture.find(OUTLINE, cx).is_none());

    fixture.decorate(FREE, cx);
    let outline = fixture.find(OUTLINE, cx).unwrap();
    assert_eq!(outline.bounds(), fixture.viewport(cx));

    let tiling = Tiling {
        left: true,
        ..Tiling::default()
    };
    fixture.decorate(Decorations::Client { tiling }, cx);
    assert!(fixture.find(OUTLINE, cx).is_none());
}

/// The window of the test platform cannot be moved: it panics when it is asked to. Nothing else
/// that a drag of the bar could reach panics so.
#[gpui_kit::test]
#[should_panic(expected = "not implemented")]
fn a_drag_of_the_bar_moves_the_window(cx: &mut TestAppContext) {
    let fixture = Fixture::open_undecorated(Tiling::default(), cx);

    fixture.act(cx, |window, cx| {
        let start = window.find(BAR).bounds().center();

        window.drag(start, start + point(px(20.), px(0.)), cx);
    });
}

/// The window of the test platform cannot be maximized either, and panics in the same way. The
/// pointer rests between the presses, so the panic is not the one of a move, and it takes both
/// presses: see `a_single_click_of_the_bar_does_nothing`.
#[gpui_kit::test]
#[should_panic(expected = "not implemented")]
fn a_double_click_of_the_bar_maximizes_the_window(cx: &mut TestAppContext) {
    let fixture = Fixture::open_undecorated(Tiling::default(), cx);

    fixture.act(cx, |window, cx| window.double_click(BAR, cx));
}

#[gpui_kit::test]
fn a_single_click_of_the_bar_does_nothing(cx: &mut TestAppContext) {
    let fixture = Fixture::open_undecorated(Tiling::default(), cx);

    fixture.act(cx, |window, cx| window.click(BAR, cx));

    assert!(fixture.has_bar(cx));
}

/// The test platform has no menu of the window, and panics in the same way. The bar asks for
/// nothing else with the right button: moves and maximizing belong to the left one.
#[gpui_kit::test]
#[should_panic(expected = "not implemented")]
fn a_right_click_of_the_bar_opens_the_menu_of_the_window(cx: &mut TestAppContext) {
    let fixture = Fixture::open_undecorated(Tiling::default(), cx);

    fixture.act(cx, |window, cx| window.right_click(BAR, cx));
}

#[gpui_kit::test]
fn a_drag_that_began_elsewhere_does_not_move_the_window(cx: &mut TestAppContext) {
    let fixture = Fixture::open_undecorated(Tiling::default(), cx);

    fixture.act(cx, |window, cx| {
        let bar = window.find(BAR).bounds().center();
        let close = window.find("close").bounds().center();
        let content = bar + point(px(0.), size::HEADER);

        window.drag(close, bar, cx);
        window.drag(content, bar, cx);
    });

    assert!(fixture.has_bar(cx));
}
