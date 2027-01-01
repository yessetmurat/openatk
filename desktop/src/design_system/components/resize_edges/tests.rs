use gpui_kit::Tiling;

use super::*;

fn edges(tiling: Tiling) -> Vec<ResizeEdge> {
    free_edges(Decorations::Client { tiling })
}

#[test]
fn a_free_window_resizes_by_every_side_and_corner() {
    assert_eq!(
        edges(Tiling::default()),
        [
            ResizeEdge::Top,
            ResizeEdge::Bottom,
            ResizeEdge::Left,
            ResizeEdge::Right,
            ResizeEdge::TopLeft,
            ResizeEdge::TopRight,
            ResizeEdge::BottomLeft,
            ResizeEdge::BottomRight,
        ]
    );
}

#[test]
fn a_tiled_side_and_its_corners_do_not_resize() {
    let tiling = Tiling {
        top: true,
        left: true,
        ..Tiling::default()
    };

    assert_eq!(
        edges(tiling),
        [
            ResizeEdge::Bottom,
            ResizeEdge::Right,
            ResizeEdge::BottomRight
        ]
    );
}

#[test]
fn a_maximized_window_does_not_resize() {
    assert!(edges(Tiling::tiled()).is_empty());
}

#[test]
fn the_frame_of_the_desktop_resizes_by_itself() {
    assert!(free_edges(Decorations::Server).is_empty());
}
