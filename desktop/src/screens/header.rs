//! The mouse's name, its profile and its battery.

use gpui_kit::{App, Div, Entity, ParentElement, Styled, div};

use crate::design_system::components::{Picker, PickerLook, PickerOption, muted};
use crate::design_system::theme;
use crate::design_system::tokens::{TITLE_WEIGHT, size, space};
use crate::model::{BatteryDisplay, MouseModel, strings};

/// The mouse's name, profile picker and battery, or the not-connected text.
pub(super) fn header(model: &Entity<MouseModel>, cx: &App) -> Div {
    let bar = div()
        .h(size::HEADER)
        .flex()
        .flex_none()
        .items_center()
        .gap(space::XXL)
        .px(space::XXXL)
        .border_b_1()
        .border_color(theme::colors(cx).line);

    let Some(snapshot) = model.read(cx).snapshot() else {
        return bar.child(muted(strings::NOT_CONNECTED, cx));
    };

    let name = div()
        .flex_1()
        .font_weight(TITLE_WEIGHT)
        .child(snapshot.model_name.clone());

    bar.child(name)
        .child(profile_picker(model, snapshot.profile, cx))
        .child(muted(strings::battery(BatteryDisplay::from(snapshot)), cx))
}

fn profile_picker(model: &Entity<MouseModel>, current: u8, cx: &App) -> Picker {
    let choices = model.read(cx).profile_choices();
    let options = choices
        .iter()
        .map(|choice| PickerOption {
            title: strings::profile(choice.value).into(),
            is_current: choice.value == current,
            is_enabled: choice.is_selectable,
        })
        .collect();

    let model = model.clone();

    Picker::new(
        "profile",
        strings::PROFILE_LABEL,
        options,
        move |index, _, cx| {
            model.update(cx, |model, cx| {
                model.select_profile(choices[index].value);
                cx.notify();
            });
        },
    )
    .look(PickerLook::Quiet)
}
