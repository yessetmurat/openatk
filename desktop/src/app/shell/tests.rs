use gpui_kit::TestAppContext;
use openatk_core::device::MouseCommand;
use tempfile::TempDir;

use super::*;
use crate::app;
use crate::model::test_support::{FakeLoginItem, RecordingSink, preferences_in};

/// The shell of an app whose user turned the tray icon off, so the tests leave the real tray alone.
struct Fixture {
    shell: Entity<Shell>,
    settings: Entity<AppSettings>,
    sink: RecordingSink,
    _folder: TempDir,
}

impl Fixture {
    fn without_icon(cx: &mut TestAppContext) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let mut preferences = preferences_in(folder.path());
        preferences.set_tray_icon(false).unwrap();

        let sink = RecordingSink::default();
        let model_sink = sink.clone();
        let (tray_events, _) = async_channel::unbounded();

        cx.update(app::initialize);
        let model = cx.new(|_| MouseModel::new(Box::new(model_sink)));
        let login_item = Box::new(FakeLoginItem::default());
        let settings = cx.new(|_| AppSettings::new(preferences, login_item));
        let shell_settings = settings.clone();
        let shell = cx.new(|cx| Shell::new(model, shell_settings, tray_events, cx));

        Self {
            shell,
            settings,
            sink,
            _folder: folder,
        }
    }

    fn ask_for_window(&self, cx: &mut TestAppContext) {
        self.shell
            .update(cx, |shell, cx| shell.handle(TrayEvent::Open, cx));
    }
}

#[gpui_kit::test]
fn background_polling_is_off_without_the_icon(cx: &mut TestAppContext) {
    let fixture = Fixture::without_icon(cx);

    fixture.settings.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();

    assert_eq!(
        fixture.sink.commands(),
        [MouseCommand::SetBackgroundPolling(false)]
    );
}

#[gpui_kit::test]
fn asking_twice_opens_one_window(cx: &mut TestAppContext) {
    let fixture = Fixture::without_icon(cx);

    fixture.ask_for_window(cx);
    fixture.ask_for_window(cx);
    cx.run_until_parked();
    fixture.ask_for_window(cx);
    cx.run_until_parked();

    assert_eq!(cx.windows().len(), 1);
}

#[gpui_kit::test]
fn a_closed_window_can_be_opened_again(cx: &mut TestAppContext) {
    let fixture = Fixture::without_icon(cx);
    fixture.ask_for_window(cx);
    cx.run_until_parked();

    cx.update_window(cx.windows()[0], |_, window, _| window.remove_window())
        .unwrap();
    cx.run_until_parked();
    assert!(cx.windows().is_empty());

    fixture.ask_for_window(cx);
    cx.run_until_parked();
    assert_eq!(cx.windows().len(), 1);
}
