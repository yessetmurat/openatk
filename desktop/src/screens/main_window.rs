//! The window: the navigation, and beside it the header, the section and the error line.

use gpui_kit::{
    AnyView, AppContext, Context, Div, Entity, IntoElement, ParentElement, Render, ScrollHandle,
    Styled, Window, div,
};

use crate::design_system::components::{error_line, rail_item, scroll_area};
use crate::design_system::tokens::{BODY_TEXT, size, space};
use crate::design_system::{fonts, theme};
use crate::model::{AppSettings, MouseModel};
use crate::screens::buttons::ButtonsView;
use crate::screens::header::header;
use crate::screens::performance::PerformanceView;
use crate::screens::section::Section;
use crate::screens::sensor::SensorView;
use crate::screens::settings::SettingsView;

/// The content of the window.
pub struct MainWindow {
    model: Entity<MouseModel>,
    settings: Entity<AppSettings>,
    section: Section,
    view: AnyView,
    scroll: ScrollHandle,
}

impl MainWindow {
    /// Creates the content of `window`, on the first section.
    #[must_use]
    pub fn new(
        model: Entity<MouseModel>,
        settings: Entity<AppSettings>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        theme::set_appearance(window.appearance(), cx);

        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        cx.observe(&settings, |_, _, cx| cx.notify()).detach();
        cx.observe_window_appearance(window, |_, window, cx| {
            theme::set_appearance(window.appearance(), cx);
            cx.refresh_windows();
        })
        .detach();
        cx.observe_window_activation(window, Self::activation_changed)
            .detach();
        cx.on_release(|this, cx| this.leave_section(cx)).detach();

        let section = Section::Performance;
        let view = Self::view_of(section, &model, &settings, window, cx);

        Self {
            model,
            settings,
            section,
            view,
            scroll: ScrollHandle::new(),
        }
    }

    fn view_of(
        section: Section,
        model: &Entity<MouseModel>,
        settings: &Entity<AppSettings>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyView {
        let (model, settings) = (model.clone(), settings.clone());

        match section {
            Section::Performance => cx.new(|cx| PerformanceView::new(model, window, cx)).into(),
            Section::Buttons => cx
                .new(|cx| ButtonsView::new(model, settings, window, cx))
                .into(),
            Section::Sensor => cx.new(|cx| SensorView::new(model, window, cx)).into(),
            Section::Settings => cx.new(|cx| SettingsView::new(model, settings, cx)).into(),
        }
    }

    fn show(&mut self, section: Section, window: &mut Window, cx: &mut Context<Self>) {
        if section == self.section {
            return;
        }

        self.leave_section(cx);
        self.section = section;
        self.view = Self::view_of(section, &self.model, &self.settings, window, cx);
        self.scroll = ScrollHandle::new();
        cx.notify();
    }

    /// Drops what was begun in the section and not sent. Text typed into a field is sent before, when a
    /// press elsewhere takes the keyboard from it; here only a closed window still has some.
    fn leave_section(&self, cx: &mut gpui_kit::App) {
        self.model.update(cx, |model, cx| {
            model.cancel_capture();
            model.cancel_confirmation();
            model.discard_field_edit();
            cx.notify();
        });
    }

    /// Without the tray icon nothing polls in the background, so the window catches up when it
    /// comes to the front. A capture must not take the keyboard from another app.
    fn activation_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let is_active = window.is_window_active();

        self.model.update(cx, |model, cx| {
            if is_active {
                model.refresh();
            } else {
                model.cancel_capture();
                cx.notify();
            }
        });
    }

    fn rail(&self, cx: &mut Context<Self>) -> Div {
        let items = Section::ALL.map(|section| {
            rail_item(
                section.title(),
                section.icon(),
                section.title(),
                section == self.section,
                cx,
            )
            .on_click(cx.listener(move |this, _, window, cx| this.show(section, window, cx)))
        });

        div()
            .w(size::RAIL)
            .flex()
            .flex_none()
            .flex_col()
            .gap(space::XXS)
            .p(space::S)
            .bg(theme::colors(cx).rail)
            .children(items)
    }
}

impl Render for MainWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = theme::colors(cx);
        let error_text = self
            .model
            .read(cx)
            .error_text()
            .or(self.settings.read(cx).error_text())
            .map(|text| text.to_owned().into());

        let content = div().p(space::XXXL).child(self.view.clone());
        let detail = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(header(&self.model, cx))
            .child(scroll_area("section", &self.scroll, content, cx))
            .children(error_text.map(|text| error_line(text, cx)));

        div()
            .size_full()
            .flex()
            .bg(colors.background)
            .text_color(colors.text)
            .text_size(BODY_TEXT)
            .font_family(fonts::FAMILY)
            .child(self.rail(cx))
            .child(detail)
    }
}

#[cfg(test)]
mod tests;
