//! The window: the navigation, and beside it the header, the section and the error line. Where the
//! desktop draws no title bar, they are under the window's own.

use std::rc::Rc;

use gpui_kit::{
    AnyView, AppContext, Context, Decorations, Div, Entity, IntoElement, ParentElement, Render,
    ScrollHandle, Styled, Window, div,
};

use crate::design_system::components::{
    error_line, rail_item, resize_edges, scroll_area, title_bar, window_outline,
};
use crate::design_system::tokens::{BODY_TEXT, size, space};
use crate::design_system::{fonts, theme};
use crate::model::{AppSettings, MouseModel, strings};
use crate::platform::KeyCapture;
use crate::screens::buttons::{ButtonsView, TakeKeyboard};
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
    take_keyboard: TakeKeyboard,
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
        let take_keyboard: TakeKeyboard =
            Rc::new(|window, events| Ok(Box::new(KeyCapture::start(window, events)?)));

        Self::with_keyboard(model, settings, take_keyboard, window, cx)
    }

    /// Creates the content, whose captures of a key open with `take_keyboard`.
    fn with_keyboard(
        model: Entity<MouseModel>,
        settings: Entity<AppSettings>,
        take_keyboard: TakeKeyboard,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        theme::set_appearance(window.appearance(), cx);

        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        cx.observe(&settings, |_, _, cx| cx.notify()).detach();
        // It also comes when the desktop tells who draws the title bar.
        cx.observe_window_appearance(window, |_, window, cx| {
            theme::set_appearance(window.appearance(), cx);
            cx.refresh_windows();
        })
        .detach();
        cx.observe_window_activation(window, Self::activation_changed)
            .detach();
        cx.on_release(|this, cx| this.leave_section(cx)).detach();

        let section = Section::Performance;
        let view = Self::view_of(section, &model, &settings, &take_keyboard, window, cx);

        Self {
            model,
            settings,
            section,
            view,
            scroll: ScrollHandle::new(),
            take_keyboard,
        }
    }

    fn view_of(
        section: Section,
        model: &Entity<MouseModel>,
        settings: &Entity<AppSettings>,
        take_keyboard: &TakeKeyboard,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyView {
        let (model, settings) = (model.clone(), settings.clone());

        match section {
            Section::Performance => cx.new(|cx| PerformanceView::new(model, window, cx)).into(),
            Section::Buttons => cx
                .new(|cx| ButtonsView::new(model, settings, take_keyboard.clone(), window, cx))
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
        self.view = Self::view_of(
            section,
            &self.model,
            &self.settings,
            &self.take_keyboard,
            window,
            cx,
        );
        self.scroll = ScrollHandle::new();
        cx.notify();
    }

    /// Drops what was begun in the section and not sent. Text typed into a field is sent before,
    /// when a press elsewhere takes the keyboard from it; here only a closed window still has some.
    fn leave_section(&self, cx: &mut gpui_kit::App) {
        self.model.update(cx, |model, cx| {
            model.cancel_capture();
            model.cancel_confirmation();
            model.discard_field_edit();
            cx.notify();
        });
    }

    /// Without the tray icon nothing polls in the background, so the window catches up when it
    /// comes to the front. A capture that does not end by itself must not take the keyboard from
    /// another app.
    fn activation_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let is_active = window.is_window_active();

        self.model.update(cx, |model, cx| {
            if is_active {
                model.refresh();
            } else if KeyCapture::ENDS_WHEN_INACTIVE {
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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

        let title_bar = match window.window_decorations() {
            Decorations::Server => None,
            Decorations::Client { .. } => {
                Some(title_bar(strings::APP_NAME, strings::CLOSE, window, cx))
            }
        };
        let body = div()
            .flex_1()
            .min_h_0()
            .flex()
            .child(self.rail(cx))
            .child(detail);

        div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(colors.background)
            .text_color(colors.text)
            .text_size(BODY_TEXT)
            .font_family(fonts::FAMILY)
            .children(title_bar)
            .child(body)
            .children(window_outline(window, cx))
            .children(resize_edges(window))
    }
}

#[cfg(test)]
mod tests;
