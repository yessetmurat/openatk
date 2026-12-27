//! Starts the app and joins its parts: the mouse service, the model, the tray and the window.

mod shell;

use std::env;

use async_channel::{Receiver, Sender};
use gpui_kit::{App, AppContext, Entity, QuitMode};
use openatk_core::device::{MouseEvent, MouseService};

use crate::design_system::assets::Assets;
use crate::design_system::{fonts, theme};
use crate::model::{AppSettings, MouseModel, Preferences};
use crate::platform::{self, LaunchAtLogin, TrayEvent};

use shell::Shell;

/// The argument the system starts the app with at sign-in: it then opens in the tray alone.
const IN_TRAY_ARGUMENT: &str = "--in-tray";

/// The name by which a second start finds the running copy.
const INSTANCE_NAME: &str = "app.openatk";

/// Runs the app until the user quits it. A second start only brings up the window of the first.
pub fn run() {
    let in_tray = env::args().any(|argument| argument == IN_TRAY_ARGUMENT);
    let (requests, requested) = async_channel::unbounded();
    let window_requests = requests.clone();

    let is_first = platform::claim_single_instance(INSTANCE_NAME, !in_tray, move || {
        // This fails only while the app quits.
        let _ = window_requests.try_send(TrayEvent::Open);
    });

    if !is_first {
        return;
    }

    gpui_kit::platform::application()
        .with_assets(Assets)
        // The app goes on in the tray without a window.
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx| start(in_tray, requests, requested, cx));
}

/// Prepares the toolkit; the screens need it before they are shown.
///
/// # Panics
/// When the bundled fonts are damaged.
pub fn initialize(cx: &mut App) {
    gpui_kit::base::init(cx);
    fonts::load(cx).expect("the bundled fonts are valid");
    theme::set_appearance(cx.window_appearance(), cx);
}

fn start(in_tray: bool, requests: Sender<TrayEvent>, requested: Receiver<TrayEvent>, cx: &mut App) {
    initialize(cx);

    let model = connect(cx);
    let settings = cx.new(|_| {
        AppSettings::new(
            Preferences::load(&Preferences::default_path()),
            Box::new(LaunchAtLogin::new(IN_TRAY_ARGUMENT)),
        )
    });
    let shell = cx.new(|cx| Shell::new(model, settings, requests, cx));

    shell.update(cx, |shell, cx| {
        // Without the icon the app would have nothing on screen.
        if !in_tray || !shell.is_in_tray() {
            shell.open_window(cx);
        }
    });

    // The task holds the shell for as long as the app runs.
    cx.spawn(async move |cx| {
        while let Ok(event) = requested.recv().await {
            shell.update(cx, |shell, cx| shell.handle(event, cx));
        }
    })
    .detach();
}

/// Starts the mouse service and a model that follows its events.
fn connect(cx: &mut App) -> Entity<MouseModel> {
    let (sender, events) = async_channel::unbounded::<MouseEvent>();
    let service = MouseService::start(move |event| {
        // This fails only while the app quits.
        let _ = sender.try_send(event);
    });
    let model = cx.new(|_| MouseModel::new(Box::new(service)));

    let followed = model.clone();
    cx.spawn(async move |cx| {
        while let Ok(event) = events.recv().await {
            followed.update(cx, |model, cx| {
                model.apply(event);
                cx.notify();
            });
        }
    })
    .detach();

    model
}
