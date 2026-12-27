//! The app around the mouse: its tray icon and its window.

use async_channel::Sender;
use gpui_kit::base::Root;
use gpui_kit::{
    App, AppContext, Context, Entity, Subscription, TitlebarOptions, WindowBounds, WindowHandle,
    WindowOptions,
};

use crate::design_system::tokens::size;
use crate::model::{AppSettings, MouseModel, strings};
use crate::platform::{Tray, TrayEvent};
use crate::screens::MainWindow;

/// The one window of the app.
enum MainWindowState {
    Closed,
    /// Asked for, and not there yet.
    Opening,
    Open(WindowHandle<Root>),
}

/// The app around the mouse. It lives as long as the app, with or without a window.
pub(super) struct Shell {
    model: Entity<MouseModel>,
    settings: Entity<AppSettings>,
    tray: Option<Tray>,
    tray_events: Sender<TrayEvent>,
    window: MainWindowState,
    /// Whether the tray icon was wanted when the settings were last looked at.
    wants_tray: Option<bool>,
    _subscriptions: [Subscription; 3],
}

impl Shell {
    /// Creates the shell and puts the icon into the tray if the user wants it there.
    pub(super) fn new(
        model: Entity<MouseModel>,
        settings: Entity<AppSettings>,
        tray_events: Sender<TrayEvent>,
        cx: &mut Context<Self>,
    ) -> Self {
        let shell = cx.weak_entity();
        let subscriptions = [
            cx.observe(&model, |shell, _, cx| shell.update_tray(cx)),
            cx.observe(&settings, |shell, _, cx| shell.apply_tray_preference(cx)),
            cx.on_window_closed(move |cx, _| {
                // This fails only while the app quits.
                let _ = shell.update(cx, Self::window_closed);
            }),
        ];

        let mut shell = Self {
            model,
            settings,
            tray: None,
            tray_events,
            window: MainWindowState::Closed,
            wants_tray: None,
            _subscriptions: subscriptions,
        };
        shell.apply_tray_preference(cx);

        shell
    }

    /// Returns whether the tray icon is there, so the app can be reached without its window.
    pub(super) fn is_in_tray(&self) -> bool {
        self.tray.is_some()
    }

    /// Does what the user asked for in the tray, or with a second start.
    pub(super) fn handle(&mut self, event: TrayEvent, cx: &mut Context<Self>) {
        match event {
            TrayEvent::Open => self.open_window(cx),
            TrayEvent::Pick(target) => {
                // The notification also takes back the check that the system gave the item.
                self.model.update(cx, |model, cx| {
                    model.pick(target);
                    cx.notify();
                });
            }
            TrayEvent::Quit => cx.quit(),
        }
    }

    /// Brings up the window, opening it when there is none.
    pub(super) fn open_window(&mut self, cx: &mut Context<Self>) {
        match &self.window {
            MainWindowState::Opening => return,
            MainWindowState::Open(window) => {
                let is_shown = window
                    .update(cx, |_, window, _| window.activate_window())
                    .is_ok();

                if is_shown {
                    return;
                }
            }
            MainWindowState::Closed => {}
        }

        self.window = MainWindowState::Opening;
        let (model, settings) = (self.model.clone(), self.settings.clone());

        cx.spawn(async move |this, cx| {
            let opened = cx
                .update(|cx| {
                    cx.open_window(window_options(cx), |window, cx| {
                        let view = cx.new(|cx| MainWindow::new(model, settings, window, cx));

                        cx.new(|cx| Root::new(view, window, cx))
                    })
                })
                .await;

            // This fails only while the app quits.
            let _ = this.update(cx, |shell, cx| match opened {
                Ok(window) => shell.window = MainWindowState::Open(window),
                Err(error) => {
                    eprintln!("openatk could not open its window: {error:#}");
                    shell.window_closed(cx);
                }
            });
        })
        .detach();
    }

    fn window_closed(&mut self, cx: &mut Context<Self>) {
        self.window = MainWindowState::Closed;

        // Without the icon there is no way back to the window.
        if !self.is_in_tray() {
            cx.quit();
        }
    }

    /// Makes the tray and the background polling follow the user's choice: only the tray shows the
    /// battery while the window is closed.
    fn apply_tray_preference(&mut self, cx: &mut Context<Self>) {
        let is_wanted = self.settings.read(cx).tray_icon();

        if self.wants_tray.replace(is_wanted) == Some(is_wanted) {
            return;
        }

        self.model.read(cx).set_background_polling(is_wanted);

        if !is_wanted {
            self.tray = None;
            return;
        }

        let snapshot = self.model.read(cx).snapshot();

        match Tray::new(snapshot, self.tray_events.clone()) {
            Ok(tray) => self.tray = Some(tray),
            Err(error) => self.report_tray_failure(&error.to_string(), cx),
        }
    }

    fn update_tray(&mut self, cx: &mut Context<Self>) {
        let Some(tray) = &mut self.tray else {
            return;
        };

        if let Err(error) = tray.show(self.model.read(cx).snapshot()) {
            self.report_tray_failure(&error.to_string(), cx);
        }
    }

    fn report_tray_failure(&self, reason: &str, cx: &mut Context<Self>) {
        self.settings.update(cx, |settings, cx| {
            settings.report(strings::tray_icon_failed(reason));
            cx.notify();
        });
    }
}

fn window_options(cx: &App) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::centered(None, size::WINDOW, cx)),
        titlebar: Some(TitlebarOptions {
            title: Some(strings::APP_NAME.into()),
            ..TitlebarOptions::default()
        }),
        is_resizable: false,
        ..WindowOptions::default()
    }
}

#[cfg(test)]
mod tests;
