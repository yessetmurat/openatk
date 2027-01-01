//! The app's own settings.

use gpui_kit::{
    AnyElement, App, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    Styled, TestSupportExt, Window, div,
};

use crate::design_system::components::{card, footnote, muted, row, switch};
use crate::design_system::tokens::space;
use crate::model::{AppSettings, MouseModel, strings};

/// The app's own settings and the versions. Nothing here writes to the mouse.
pub(super) struct SettingsView {
    model: Entity<MouseModel>,
    settings: Entity<AppSettings>,
}

impl SettingsView {
    pub(super) fn new(
        model: Entity<MouseModel>,
        settings: Entity<AppSettings>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        cx.observe(&settings, |_, _, cx| cx.notify()).detach();

        Self { model, settings }
    }

    fn switch_row(
        &self,
        label: &'static str,
        is_on: bool,
        can_change: bool,
        change: fn(&mut AppSettings, bool),
        cx: &App,
    ) -> AnyElement {
        let settings = self.settings.clone();
        let switch = switch(label, label, is_on, cx)
            .disabled(!can_change)
            .on_change(move |is_on, _, _, cx| {
                settings.update(cx, |settings, cx| {
                    change(settings, is_on);
                    cx.notify();
                });
            });

        row(label).child(switch).into_any_element()
    }
}

fn value_row(label: &'static str, value: String, cx: &App) -> AnyElement {
    row(label).child(muted(value, cx)).into_any_element()
}

impl Render for SettingsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let settings = self.settings.read(cx);
        let snapshot = self.model.read(cx).snapshot();
        let firmware = snapshot.and_then(|snapshot| snapshot.firmware);
        let dongle_firmware = snapshot.and_then(|snapshot| snapshot.dongle_firmware);

        let switches = [
            self.switch_row(
                strings::SHOW_TRAY_ICON,
                settings.tray_icon(),
                settings.can_change_tray_icon(),
                AppSettings::set_tray_icon,
                cx,
            ),
            self.switch_row(
                strings::LAUNCH_AT_LOGIN,
                settings.launches_at_login(),
                settings.can_change_launch_at_login(),
                AppSettings::set_launch_at_login,
                cx,
            ),
        ];

        let versions = [
            Some(value_row(
                strings::VERSION,
                env!("CARGO_PKG_VERSION").to_owned(),
                cx,
            )),
            firmware.map(|version| value_row(strings::FIRMWARE, version.to_string(), cx)),
            dongle_firmware
                .map(|version| value_row(strings::DONGLE_FIRMWARE, version.to_string(), cx)),
        ]
        .into_iter()
        .flatten();

        let page = div().flex().flex_col().gap(space::L);

        if settings.has_tray_host() {
            return page.child(card(switches.into_iter().chain(versions), cx));
        }

        // The line stands under the switches it is about.
        let no_tray = footnote(strings::NO_TRAY, cx)
            .id(strings::NO_TRAY)
            .test_support();

        page.child(card(switches, cx))
            .child(no_tray)
            .child(card(versions, cx))
    }
}
