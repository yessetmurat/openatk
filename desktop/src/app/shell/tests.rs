use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::{TestAppContext, px};
use openatk_core::device::MouseCommand;
use tempfile::TempDir;

use super::*;
use crate::app;
use crate::model::test_support::{FakeLoginItem, RecordingSink, preferences_in};

/// Stands in for the tray.
#[derive(Clone, Default)]
struct FakeTray {
    made_icons: Rc<Cell<usize>>,
    /// Shared with every icon that is there.
    icons: Rc<()>,
    refuses: Rc<Cell<bool>>,
}

struct FakeIcon {
    _tray: Rc<()>,
}

impl Icon for FakeIcon {
    fn show(&mut self, _: Option<&MouseSnapshot>) -> Result<(), Box<dyn Error>> {
        Ok(())
    }
}

impl FakeTray {
    fn icon_maker(&self) -> MakeIcon {
        let tray = self.clone();

        Box::new(move |_, _| {
            tray.made_icons.set(tray.made_icons.get() + 1);

            if tray.refuses.get() {
                return Err("the tray refuses".into());
            }

            Ok(Box::new(FakeIcon {
                _tray: tray.icons.clone(),
            }))
        })
    }
}

/// The shell of an app that never reaches the real tray.
struct Fixture {
    shell: Entity<Shell>,
    settings: Entity<AppSettings>,
    sink: RecordingSink,
    tray: FakeTray,
    _folder: TempDir,
}

impl Fixture {
    /// The user turned the icon off.
    fn without_icon(cx: &mut TestAppContext) -> Self {
        Self::with(
            FakeTray::default(),
            |settings| settings.set_tray_icon(false),
            cx,
        )
    }

    /// The user wants the icon.
    fn with_icon(has_tray_host: bool, cx: &mut TestAppContext) -> Self {
        Self::with(
            FakeTray::default(),
            |settings| settings.set_has_tray_host(has_tray_host),
            cx,
        )
    }

    /// The user wants the icon, and the tray refuses it.
    fn with_refused_icon(cx: &mut TestAppContext) -> Self {
        let tray = FakeTray::default();
        tray.refuses.set(true);

        Self::with(tray, |_| {}, cx)
    }

    fn with(
        tray: FakeTray,
        prepare: impl FnOnce(&mut AppSettings),
        cx: &mut TestAppContext,
    ) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let login_item = Box::new(FakeLoginItem::default());
        let mut settings = AppSettings::new(preferences_in(folder.path()), login_item);
        prepare(&mut settings);

        let sink = RecordingSink::default();
        let model_sink = sink.clone();
        let (tray_events, _) = async_channel::unbounded();

        cx.update(app::initialize);
        let model = cx.new(|_| MouseModel::new(Box::new(model_sink)));
        let settings = cx.new(|_| settings);
        let shell_settings = settings.clone();
        let make_icon = tray.icon_maker();
        let shell = cx.new(|cx| Shell::new(model, shell_settings, tray_events, make_icon, cx));

        Self {
            shell,
            settings,
            sink,
            tray,
            _folder: folder,
        }
    }

    fn change(&self, cx: &mut TestAppContext, change: impl FnOnce(&mut AppSettings)) {
        self.settings.update(cx, |settings, cx| {
            change(settings);
            cx.notify();
        });
        cx.run_until_parked();
    }

    /// Returns how many icons are in the tray.
    fn icon_count(&self) -> usize {
        // The fixture and the maker of the icons share the tray too.
        Rc::strong_count(&self.tray.icons) - 2
    }

    fn is_in_tray(&self, cx: &TestAppContext) -> bool {
        self.shell.read_with(cx, |shell, _| shell.is_in_tray())
    }

    fn error_text(&self, cx: &TestAppContext) -> Option<String> {
        self.settings
            .read_with(cx, |settings, _| settings.error_text().map(str::to_owned))
    }

    fn ask_for_window(&self, cx: &mut TestAppContext) {
        self.shell
            .update(cx, |shell, cx| shell.handle(TrayEvent::Open, cx));
    }
}

#[gpui_kit::test]
fn background_polling_is_off_without_the_icon(cx: &mut TestAppContext) {
    let fixture = Fixture::without_icon(cx);

    fixture.change(cx, |_| {});

    assert_eq!(
        fixture.sink.commands(),
        [MouseCommand::SetBackgroundPolling(false)]
    );
}

#[gpui_kit::test]
fn without_a_tray_there_is_no_icon_and_no_background_polling(cx: &mut TestAppContext) {
    let fixture = Fixture::with_icon(false, cx);

    fixture.change(cx, |_| {});

    assert_eq!(fixture.tray.made_icons.get(), 0);
    assert_eq!(
        fixture.sink.commands(),
        [MouseCommand::SetBackgroundPolling(false)]
    );
    assert_eq!(fixture.error_text(cx), None);
}

#[gpui_kit::test]
fn the_icon_and_the_background_polling_follow_the_tray(cx: &mut TestAppContext) {
    let fixture = Fixture::with_icon(false, cx);

    fixture.change(cx, |settings| settings.set_has_tray_host(true));
    assert_eq!(fixture.tray.made_icons.get(), 1);

    fixture.change(cx, |settings| settings.set_has_tray_host(false));
    assert_eq!(fixture.tray.made_icons.get(), 1);

    fixture.change(cx, |settings| settings.set_has_tray_host(true));
    assert_eq!(fixture.tray.made_icons.get(), 2);
    assert_eq!(
        fixture.sink.commands(),
        [false, true, false, true].map(MouseCommand::SetBackgroundPolling)
    );
}

#[gpui_kit::test]
fn an_icon_that_cannot_be_made_is_reported(cx: &mut TestAppContext) {
    let fixture = Fixture::with_refused_icon(cx);

    assert_eq!(fixture.tray.made_icons.get(), 1);
    assert!(!fixture.is_in_tray(cx));
    assert!(fixture.error_text(cx).is_some());
}

#[gpui_kit::test]
fn an_icon_that_returns_takes_its_error_back(cx: &mut TestAppContext) {
    let fixture = Fixture::with_refused_icon(cx);

    fixture.tray.refuses.set(false);
    fixture.change(cx, |settings| settings.set_has_tray_host(false));
    fixture.change(cx, |settings| settings.set_has_tray_host(true));

    assert_eq!(fixture.icon_count(), 1);
    assert_eq!(fixture.error_text(cx), None);
}

/// An icon kept without its tray would hold an app in the background that nobody can reach.
#[gpui_kit::test]
fn the_icon_goes_with_its_tray(cx: &mut TestAppContext) {
    let fixture = Fixture::with_icon(true, cx);
    assert_eq!(fixture.icon_count(), 1);
    assert!(fixture.is_in_tray(cx));

    fixture.change(cx, |settings| settings.set_has_tray_host(false));

    assert_eq!(fixture.icon_count(), 0);
    assert!(!fixture.is_in_tray(cx));
}

/// Whether the app goes on is not seen here: the test platform ignores a request to quit.
#[gpui_kit::test]
fn after_its_tray_is_gone_the_app_still_opens_a_window(cx: &mut TestAppContext) {
    let fixture = Fixture::with_icon(true, cx);

    fixture.change(cx, |settings| settings.set_has_tray_host(false));
    assert!(cx.windows().is_empty());

    fixture.ask_for_window(cx);
    cx.run_until_parked();
    assert_eq!(cx.windows().len(), 1);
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

#[gpui_kit::test]
fn the_window_tells_the_desktop_its_app_and_its_limits(cx: &mut TestAppContext) {
    let options = cx.update(|cx| window_options(cx));
    let height = if platform::HAS_RESIZABLE_WINDOW {
        px(588.)
    } else {
        px(540.)
    };
    let opened = options.window_bounds.unwrap().get_bounds().size;

    assert_eq!(options.app_id.as_deref(), Some("app.openatk"));
    assert_eq!(options.is_resizable, platform::HAS_RESIZABLE_WINDOW);
    assert_eq!(opened, gpui_kit::size(px(800.), height));
    assert_eq!(options.window_min_size, Some(opened));
}

/// Only a window that can be resized can be left without a title bar by the desktop.
#[cfg(target_os = "linux")]
#[gpui_kit::test]
fn the_apps_own_title_bar_leaves_the_content_its_height(cx: &mut TestAppContext) {
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{Decorations, Tiling};

    use crate::design_system::tokens::space;

    let fixture = Fixture::without_icon(cx);
    fixture.ask_for_window(cx);
    cx.run_until_parked();

    let window = cx.windows()[0];
    let tiling = Tiling::default();
    cx.simulate_window_decorations_change(window, Decorations::Client { tiling });
    cx.run_until_parked();

    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let first_item = window.find(strings::PERFORMANCE).bounds();
        let content_top = first_item.top() - space::S;

        assert!(window.try_find("title-bar").is_some());
        assert_eq!(window.viewport_size().height - content_top, px(540.));
    })
    .unwrap();
}
