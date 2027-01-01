//! The app around the mouse: its tray icon and its window.

use std::error::Error;

use async_channel::Sender;
use gpui_kit::base::Root;
use gpui_kit::{
    App, AppContext, Context, Entity, Pixels, Size, Subscription, TitlebarOptions, WindowBounds,
    WindowHandle, WindowOptions,
};
use openatk_core::device::MouseSnapshot;

use crate::app::APP_ID;
use crate::design_system::tokens::size;
use crate::model::{AppSettings, MouseModel, strings};
use crate::platform::{self, Tray, TrayEvent};
use crate::screens::MainWindow;

/// The one window of the app.
enum MainWindowState {
    Closed,
    /// Asked for, and not there yet.
    Opening,
    Open(WindowHandle<Root>),
}

/// An icon in the tray; it goes when this is dropped. The tests have no tray.
pub(super) trait Icon {
    /// Shows `snapshot`.
    ///
    /// # Errors
    /// Why it cannot be shown.
    fn show(&mut self, snapshot: Option<&MouseSnapshot>) -> Result<(), Box<dyn Error>>;
}

impl Icon for Tray {
    fn show(&mut self, snapshot: Option<&MouseSnapshot>) -> Result<(), Box<dyn Error>> {
        Self::show(self, snapshot)
    }
}

/// Puts the icon into the tray, as [`Tray::new`] does.
pub(super) type MakeIcon =
    Box<dyn Fn(Option<&MouseSnapshot>, Sender<TrayEvent>) -> Result<Box<dyn Icon>, Box<dyn Error>>>;

/// The app around the mouse. It lives as long as the app, with or without a window.
pub(super) struct Shell {
    model: Entity<MouseModel>,
    settings: Entity<AppSettings>,
    icon: Option<Box<dyn Icon>>,
    tray_events: Sender<TrayEvent>,
    make_icon: MakeIcon,
    window: MainWindowState,
    /// Whether the settings asked for the tray icon when they were last looked at.
    shows_icon: Option<bool>,
    _subscriptions: [Subscription; 3],
}

impl Shell {
    /// Creates the shell and puts the icon into the tray if the user wants it there and the
    /// desktop has a tray. `make_icon` makes the icon.
    pub(super) fn new(
        model: Entity<MouseModel>,
        settings: Entity<AppSettings>,
        tray_events: Sender<TrayEvent>,
        make_icon: MakeIcon,
        cx: &mut Context<Self>,
    ) -> Self {
        let shell = cx.weak_entity();
        let subscriptions = [
            cx.observe(&model, |shell, _, cx| shell.update_tray(cx)),
            cx.observe(&settings, |shell, _, cx| shell.follow_settings(cx)),
            cx.on_window_closed(move |cx, _| {
                // This fails only while the app quits.
                let _ = shell.update(cx, Self::window_closed);
            }),
        ];

        let mut shell = Self {
            model,
            settings,
            icon: None,
            tray_events,
            make_icon,
            window: MainWindowState::Closed,
            shows_icon: None,
            _subscriptions: subscriptions,
        };
        shell.follow_settings(cx);

        shell
    }

    /// Returns whether the tray icon is there, so the app can be reached without its window.
    pub(super) fn is_in_tray(&self) -> bool {
        self.icon.is_some()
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

    /// Makes the tray and the background polling follow the user's choice and the desktop's tray:
    /// only the icon shows the battery while the window is closed. An icon that goes with its tray
    /// closes nothing, since it returns with the tray.
    fn follow_settings(&mut self, cx: &mut Context<Self>) {
        let shows_icon = self.settings.read(cx).shows_tray_icon();

        if self.shows_icon.replace(shows_icon) == Some(shows_icon) {
            return;
        }

        self.model.read(cx).set_background_polling(shows_icon);

        if !shows_icon {
            self.icon = None;
            return;
        }

        let snapshot = self.model.read(cx).snapshot();

        let made = (self.make_icon)(snapshot, self.tray_events.clone());
        let outcome = made.map(|icon| self.icon = Some(icon));

        self.show_outcome(outcome, cx);
    }

    fn update_tray(&mut self, cx: &mut Context<Self>) {
        let Some(icon) = &mut self.icon else {
            return;
        };

        let outcome = icon.show(self.model.read(cx).snapshot());

        self.show_outcome(outcome, cx);
    }

    /// Lets the settings show why the icon is not right, or that it is again.
    fn show_outcome(&self, outcome: Result<(), Box<dyn Error>>, cx: &mut Context<Self>) {
        let failure = outcome
            .err()
            .map(|error| strings::tray_icon_failed(&error.to_string()));

        self.settings.update(cx, |settings, cx| {
            settings.set_tray_failure(failure);
            cx.notify();
        });
    }
}

/// Returns the size that the window opens with, which is also its smallest. Where it can be
/// resized, the desktop can leave the title bar to the app and tells so only later: there is room
/// for the bar from the start, whoever draws it.
fn window_size() -> Size<Pixels> {
    let mut window_size = size::WINDOW;

    if platform::HAS_RESIZABLE_WINDOW {
        window_size.height += size::HEADER;
    }

    window_size
}

fn window_options(cx: &App) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::centered(None, window_size(), cx)),
        titlebar: Some(TitlebarOptions {
            title: Some(strings::APP_NAME.into()),
            ..TitlebarOptions::default()
        }),
        app_id: Some(APP_ID.to_owned()),
        is_resizable: platform::HAS_RESIZABLE_WINDOW,
        window_min_size: Some(window_size()),
        ..WindowOptions::default()
    }
}

#[cfg(test)]
mod tests;
