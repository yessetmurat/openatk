mod capture;
mod scrollbar;
mod title_bar;

use gpui_kit::base::Root;
use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, App, MouseDownEvent, MouseMoveEvent, PlatformInput, TestAppContext,
    WindowHandle,
};
use openatk_core::device::{MouseCommand, MouseEvent, MouseSnapshot};
use openatk_core::settings::{Button, ButtonAction, DpiStage, MouseAction, PollingRate};
use tempfile::TempDir;

use super::*;
use crate::app;
use crate::model::strings;
use crate::model::test_support::{
    FakeLoginItem, RecordingSink, preferences_in, sample_snapshot, stages,
};
use capture::FakeKeyboard;

/// The real window over a model that records its commands, with a keyboard that the test plays.
struct Fixture {
    window: AnyWindowHandle,
    model: Entity<MouseModel>,
    settings: Entity<AppSettings>,
    sink: RecordingSink,
    keyboard: FakeKeyboard,
    _folder: TempDir,
}

impl Fixture {
    fn open(snapshot: Option<MouseSnapshot>, cx: &mut TestAppContext) -> Self {
        let keyboard = FakeKeyboard::default();
        let sink = RecordingSink::default();
        let model_sink = sink.clone();
        let folder = tempfile::tempdir().unwrap();
        let preferences = preferences_in(folder.path());

        cx.update(app::initialize);
        let model = cx.new(|_| MouseModel::new(Box::new(model_sink)));
        let login_item = Box::new(FakeLoginItem::default());
        let settings = cx.new(|_| AppSettings::new(preferences, login_item));

        let view_model = model.clone();
        let view_settings = settings.clone();
        let take_keyboard = keyboard.opener();
        let window: WindowHandle<Root> = cx.open_window(size::WINDOW, |window, cx| {
            let view = cx.new(|cx| {
                MainWindow::with_keyboard(view_model, view_settings, take_keyboard, window, cx)
            });

            Root::new(view, window, cx)
        });

        // The keyboard focus counts only in a window that is in front.
        window
            .update(cx, |_, window, _| window.activate_window())
            .unwrap();
        cx.run_until_parked();

        let fixture = Self {
            window: window.into(),
            model,
            settings,
            sink,
            keyboard,
            _folder: folder,
        };

        if let Some(snapshot) = snapshot {
            fixture.receive(snapshot, cx);
        }

        fixture
    }

    fn receive(&self, snapshot: MouseSnapshot, cx: &mut TestAppContext) {
        self.model.update(cx, |model, cx| {
            model.apply(MouseEvent::Snapshot(snapshot));
            cx.notify();
        });
        cx.run_until_parked();
    }

    /// Opens the settings of the app, on a desktop with or without a tray.
    fn open_settings(has_tray_host: bool, cx: &mut TestAppContext) -> Self {
        let fixture = Self::open(None, cx);
        fixture.change_settings(cx, |settings| settings.set_has_tray_host(has_tray_host));
        fixture.act(cx, |window, cx| window.click(strings::SETTINGS, cx));

        fixture
    }

    fn change_settings(&self, cx: &mut TestAppContext, change: impl FnOnce(&mut AppSettings)) {
        self.settings.update(cx, |settings, cx| {
            change(settings);
            cx.notify();
        });
        cx.run_until_parked();
    }

    /// Uses the window, then lets everything that follows happen.
    fn act(&self, cx: &mut TestAppContext, action: impl FnOnce(&mut Window, &mut App)) {
        cx.update_window(self.window, |_, window, cx| {
            window.render_frame(cx);
            action(window, cx);
        })
        .unwrap();
        cx.run_until_parked();
    }

    /// Returns the writes; reads and the background polling are left out.
    fn writes(&self) -> Vec<MouseCommand> {
        self.sink
            .commands()
            .into_iter()
            .filter(|command| {
                !matches!(
                    command,
                    MouseCommand::Refresh | MouseCommand::SetBackgroundPolling(_)
                )
            })
            .collect()
    }
}

fn stage_write(index: u8, dpi: u32) -> MouseCommand {
    MouseCommand::SetStageDpi(index, DpiStage { x: dpi, y: dpi })
}

#[gpui_kit::test]
fn without_a_mouse_there_are_no_controls(cx: &mut TestAppContext) {
    let fixture = Fixture::open(None, cx);

    fixture.act(cx, |window, _| {
        assert!(window.try_find("polling").is_none());
        assert!(window.try_find_by_label(strings::SENSOR).is_some());
    });
}

#[gpui_kit::test]
fn a_pick_in_a_list_makes_one_write(cx: &mut TestAppContext) {
    let fixture = Fixture::open(Some(sample_snapshot()), cx);

    fixture.act(cx, |window, cx| window.click("polling", cx));
    fixture.act(cx, |window, cx| window.click(("option", 3_usize), cx));

    assert_eq!(
        fixture.writes(),
        [MouseCommand::SetPolling(PollingRate::Hz1000)]
    );
    fixture.act(cx, |window, _| {
        assert!(
            window.try_find(("option", 3_usize)).is_none(),
            "the list closed"
        );
    });
}

#[gpui_kit::test]
fn a_second_click_and_escape_close_the_list(cx: &mut TestAppContext) {
    let fixture = Fixture::open(Some(sample_snapshot()), cx);

    fixture.act(cx, |window, cx| window.click("polling", cx));
    fixture.act(cx, |window, cx| window.click("polling", cx));
    fixture.act(cx, |window, _| {
        assert!(window.try_find(("option", 0_usize)).is_none());
    });

    fixture.act(cx, |window, cx| window.click("polling", cx));
    fixture.act(cx, |window, cx| window.press("escape", cx));
    fixture.act(cx, |window, _| {
        assert!(window.try_find(("option", 0_usize)).is_none());
    });
    assert!(fixture.writes().is_empty());
}

#[gpui_kit::test]
fn the_keyboard_picks_in_a_list(cx: &mut TestAppContext) {
    let fixture = Fixture::open(Some(sample_snapshot()), cx);

    fixture.act(cx, |window, cx| window.click("polling", cx));
    fixture.act(cx, |window, cx| window.press("down", cx));
    fixture.act(cx, |window, cx| window.press("enter", cx));

    assert_eq!(
        fixture.writes(),
        [MouseCommand::SetPolling(PollingRate::Hz500)]
    );
}

#[gpui_kit::test]
fn typed_dpi_is_written_on_return(cx: &mut TestAppContext) {
    let fixture = Fixture::open(Some(sample_snapshot()), cx);

    fixture.act(cx, |window, cx| window.click("Stage 1", cx));
    fixture.act(cx, |window, cx| {
        window.press("ctrl-a", cx);
        window.input("950", cx);
    });
    assert!(fixture.writes().is_empty());

    fixture.act(cx, |window, cx| window.press("enter", cx));
    assert_eq!(fixture.writes(), [stage_write(0, 950)]);
}

#[gpui_kit::test]
fn typed_dpi_is_written_when_the_field_is_left(cx: &mut TestAppContext) {
    let fixture = Fixture::open(Some(sample_snapshot()), cx);

    fixture.act(cx, |window, cx| window.click("Stage 1", cx));
    fixture.act(cx, |window, cx| {
        window.press("ctrl-a", cx);
        window.input("950", cx);
    });
    fixture.act(cx, |window, cx| window.click("Stage 2", cx));

    assert_eq!(fixture.writes(), [stage_write(0, 950)]);
}

#[gpui_kit::test]
fn the_stage_buttons_stop_at_the_limits(cx: &mut TestAppContext) {
    let mut snapshot = sample_snapshot();
    snapshot.stages = stages(&[800]);
    snapshot.current_stage = 0;
    let fixture = Fixture::open(Some(snapshot), cx);

    fixture.act(cx, |window, cx| window.click("fewer", cx));
    fixture.act(cx, |window, cx| window.click("more", cx));

    assert_eq!(fixture.writes(), [MouseCommand::SetStageCount(2)]);
}

#[gpui_kit::test]
fn a_switch_asks_for_the_other_state(cx: &mut TestAppContext) {
    let fixture = Fixture::open(Some(sample_snapshot()), cx);

    fixture.act(cx, |window, cx| window.click(strings::SENSOR, cx));
    fixture.act(cx, |window, cx| window.click(strings::MOTION_SYNC, cx));

    assert_eq!(fixture.writes(), [MouseCommand::SetMotionSync(true)]);
}

#[gpui_kit::test]
fn losing_the_last_left_click_asks_first(cx: &mut TestAppContext) {
    let right_click = ButtonAction::Mouse(MouseAction::Right);
    let mut snapshot = sample_snapshot();
    snapshot.buttons = vec![(Button::Left, ButtonAction::Mouse(MouseAction::Left))];
    let fixture = Fixture::open(Some(snapshot), cx);
    let left_button = strings::button(Button::Left);

    fixture.act(cx, |window, cx| window.click(strings::BUTTONS, cx));
    fixture.act(cx, |window, cx| window.click(left_button, cx));
    fixture.act(cx, |window, cx| window.click(("option", 2_usize), cx));
    // Return must not go through with it.
    fixture.act(cx, |window, cx| window.press("enter", cx));
    assert!(fixture.writes().is_empty());

    fixture.act(cx, |window, cx| {
        let confirm = window.find_by_label(strings::CHANGE_ANYWAY);

        assert!(!confirm.path().is_empty());
        window.click("confirm", cx);
    });
    assert_eq!(
        fixture.writes(),
        [MouseCommand::SetButton(Button::Left, right_click)]
    );
}

#[gpui_kit::test]
fn escape_cancels_the_warning(cx: &mut TestAppContext) {
    let mut snapshot = sample_snapshot();
    snapshot.buttons = vec![(Button::Left, ButtonAction::Mouse(MouseAction::Left))];
    let fixture = Fixture::open(Some(snapshot), cx);

    fixture.act(cx, |window, cx| window.click(strings::BUTTONS, cx));
    fixture.act(cx, |window, cx| {
        window.click(strings::button(Button::Left), cx);
    });
    fixture.act(cx, |window, cx| window.click(("option", 2_usize), cx));
    fixture.act(cx, |window, cx| window.press("escape", cx));

    fixture.act(cx, |window, _| {
        assert!(window.try_find("confirm").is_none());
    });
    assert!(fixture.writes().is_empty());
}

#[gpui_kit::test]
fn leaving_a_section_writes_typed_text(cx: &mut TestAppContext) {
    let fixture = Fixture::open(Some(sample_snapshot()), cx);

    fixture.act(cx, |window, cx| window.click("Stage 1", cx));
    fixture.act(cx, |window, cx| {
        window.press("ctrl-a", cx);
        window.input("950", cx);
    });
    // A press takes the keyboard from the field before the release opens the section.
    fixture.act(cx, |window, cx| {
        let position = window.find(strings::SETTINGS).bounds().center();
        let press = MouseDownEvent {
            position,
            click_count: 1,
            ..MouseDownEvent::default()
        };

        window.dispatch_event(PlatformInput::MouseDown(press), cx);
    });

    assert_eq!(fixture.writes(), [stage_write(0, 950)]);
}

#[gpui_kit::test]
fn a_pointer_at_rest_does_not_take_the_highlight_from_the_keyboard(cx: &mut TestAppContext) {
    let back = ButtonAction::Mouse(MouseAction::Side1);
    let mut snapshot = sample_snapshot();
    // The list of the last button finds no room under it, so it opens under the pointer.
    snapshot.buttons = [
        Button::Left,
        Button::Right,
        Button::Middle,
        Button::Side1,
        Button::Side2,
    ]
    .map(|button| (button, back))
    .to_vec();
    let fixture = Fixture::open(Some(snapshot), cx);

    fixture.act(cx, |window, cx| window.click(strings::BUTTONS, cx));
    fixture.act(cx, |window, cx| {
        window.click(strings::button(Button::Side2), cx);
    });
    fixture.act(cx, |window, cx| window.press("down", cx));
    // The system reports a move also when only the content under the pointer changed.
    fixture.act(cx, |window, cx| {
        let event = MouseMoveEvent {
            position: window.mouse_position(),
            ..MouseMoveEvent::default()
        };

        window.dispatch_event(PlatformInput::MouseMove(event), cx);
    });
    fixture.act(cx, |window, cx| window.press("enter", cx));

    assert_eq!(
        fixture.writes(),
        [MouseCommand::SetButton(
            Button::Side2,
            ButtonAction::Mouse(MouseAction::Side2)
        )]
    );
}

#[gpui_kit::test]
fn with_a_tray_its_settings_change(cx: &mut TestAppContext) {
    let fixture = Fixture::open_settings(true, cx);

    fixture.act(cx, |window, cx| window.click(strings::SHOW_TRAY_ICON, cx));
    fixture.act(cx, |window, cx| window.click(strings::LAUNCH_AT_LOGIN, cx));

    fixture.settings.read_with(cx, |settings, _| {
        assert!(!settings.tray_icon());
        assert!(settings.launches_at_login());
    });
}

#[gpui_kit::test]
fn without_a_tray_its_settings_do_not_change(cx: &mut TestAppContext) {
    let fixture = Fixture::open_settings(false, cx);

    fixture.act(cx, |window, cx| window.click(strings::SHOW_TRAY_ICON, cx));
    fixture.act(cx, |window, cx| window.click(strings::LAUNCH_AT_LOGIN, cx));

    fixture.settings.read_with(cx, |settings, _| {
        assert!(settings.tray_icon());
        assert!(!settings.launches_at_login());
    });
    fixture.act(cx, |window, _| {
        let icon_switch = window.find(strings::SHOW_TRAY_ICON);

        assert_eq!(icon_switch.checked(), Some(true), "the saved choice shows");
    });
}

#[gpui_kit::test]
fn without_a_tray_launch_at_login_can_be_turned_off(cx: &mut TestAppContext) {
    let fixture = Fixture::open_settings(false, cx);
    fixture.change_settings(cx, |settings| settings.set_launch_at_login(true));

    fixture.act(cx, |window, cx| window.click(strings::LAUNCH_AT_LOGIN, cx));

    fixture.settings.read_with(cx, |settings, _| {
        assert!(!settings.launches_at_login());
    });
}

#[gpui_kit::test]
fn the_line_about_a_missing_tray_comes_and_goes(cx: &mut TestAppContext) {
    let fixture = Fixture::open_settings(true, cx);
    let assert_shown = |cx: &mut TestAppContext, is_shown: bool| {
        fixture.act(cx, |window, _| {
            assert_eq!(window.try_find(strings::NO_TRAY).is_some(), is_shown);
        });
    };
    assert_shown(cx, false);

    fixture.change_settings(cx, |settings| settings.set_has_tray_host(false));
    assert_shown(cx, true);

    fixture.change_settings(cx, |settings| settings.set_has_tray_host(true));
    assert_shown(cx, false);
}
