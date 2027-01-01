//! A switch.

use gpui_kit::base::{Switch, SwitchThumb, SwitchTrack};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{App, ElementId, ParentElement, SharedString, Styled, transparent_black};

use crate::design_system::theme;
use crate::design_system::tokens::{DISABLED_OPACITY, size, space};

/// A switch that is on when `is_on`; `label` names it for assistive technology.
#[must_use]
pub fn switch(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    is_on: bool,
    cx: &App,
) -> Switch {
    let colors = theme::colors(cx);

    let thumb = SwitchThumb::new(is_on)
        .size(size::SWITCH_HEIGHT - space::XXS)
        .rounded_full()
        .bg(colors.on_fill);

    let track = SwitchTrack::new("track")
        .checked(is_on)
        .w(size::SWITCH_WIDTH)
        .h(size::SWITCH_HEIGHT)
        .flex()
        .items_center()
        .px(space::HAIR)
        .rounded_full()
        .bg(if is_on { colors.accent } else { colors.muted })
        .when(is_on, Styled::justify_end)
        .child(thumb);

    Switch::new(id)
        .checked(is_on)
        .accessibility_label(label)
        .flex_none()
        .rounded_full()
        .border_1()
        .border_color(transparent_black())
        .styles(|styles| styles.disabled(|style| style.opacity(DISABLED_OPACITY)))
        .child(track)
}
