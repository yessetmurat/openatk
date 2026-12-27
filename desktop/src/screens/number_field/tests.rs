use gpui_kit::base::Root;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{App, TestAppContext, VisualTestContext, WindowHandle};
use openatk_core::device::{MouseCommand, MouseError, MouseEvent};
use openatk_core::settings::{DpiStage, PollingRate};

use super::*;
use crate::app;
use crate::design_system::tokens::size;
use crate::model::test_support::{RecordingSink, sample_snapshot, stages};

const LABEL: &str = "Stage 1";

/// A window with the field of the first stage alone, which shows 400.
struct Fixture {
    window: WindowHandle<Root>,
    field: Entity<NumberField>,
    model: Entity<MouseModel>,
    sink: RecordingSink,
}

impl Fixture {
    fn open(cx: &mut TestAppContext) -> Self {
        let sink = RecordingSink::default();
        let model_sink = sink.clone();

        cx.update(app::initialize);
        let model = cx.new(|_| {
            let mut model = MouseModel::new(Box::new(model_sink));
            model.apply(MouseEvent::Snapshot(sample_snapshot()));

            model
        });

        let mut opened = None;
        let field_model = model.clone();
        let window = cx.open_window(size::WINDOW, |window, cx| {
            let field = cx
                .new(|cx| NumberField::new(field_model, Field::Stage(0), LABEL, None, window, cx));
            opened = Some(field.clone());

            Root::new(field, window, cx)
        });

        let fixture = Self {
            window,
            field: opened.expect("the window made its content"),
            model,
            sink,
        };
        fixture.act(cx, |window, _| window.activate_window());
        fixture.act(cx, |window, cx| window.click(LABEL, cx));

        fixture
    }

    fn act(&self, cx: &mut TestAppContext, action: impl FnOnce(&mut Window, &mut App)) {
        cx.update_window(self.window.into(), |_, window, cx| {
            window.render_frame(cx);
            action(window, cx);
        })
        .unwrap();
        cx.run_until_parked();
    }

    fn change_model(&self, cx: &mut TestAppContext, change: impl FnOnce(&mut MouseModel)) {
        self.model.update(cx, |model, cx| {
            change(model);
            cx.notify();
        });
        cx.run_until_parked();
    }

    /// Returns the text on screen.
    fn text(&self, cx: &mut TestAppContext) -> String {
        self.field
            .read_with(cx, |field, cx| field.input.read(cx).value().to_string())
    }
}

#[gpui_kit::test]
fn the_field_follows_the_mouse(cx: &mut TestAppContext) {
    let fixture = Fixture::open(cx);
    let mut snapshot = sample_snapshot();
    snapshot.stages = stages(&[650]);
    assert_eq!(fixture.text(cx), "400");

    fixture.change_model(cx, |model| model.apply(MouseEvent::Snapshot(snapshot)));

    assert_eq!(fixture.text(cx), "650");
}

#[gpui_kit::test]
fn escape_brings_back_the_value_of_the_mouse(cx: &mut TestAppContext) {
    let fixture = Fixture::open(cx);

    fixture.act(cx, |window, cx| window.input("9", cx));
    assert_ne!(fixture.text(cx), "400");

    fixture.act(cx, |window, cx| window.press("escape", cx));
    assert_eq!(fixture.text(cx), "400");

    fixture.act(cx, |window, cx| window.press("enter", cx));
    assert!(fixture.sink.commands().is_empty());
}

#[gpui_kit::test]
fn text_typed_during_a_write_does_not_stay(cx: &mut TestAppContext) {
    let fixture = Fixture::open(cx);
    fixture.change_model(cx, |model| model.select_polling(PollingRate::Hz500));

    fixture.act(cx, |window, cx| window.input("9", cx));

    assert_eq!(fixture.text(cx), "400");
}

#[gpui_kit::test]
fn a_failed_write_brings_back_the_value_of_the_mouse(cx: &mut TestAppContext) {
    let fixture = Fixture::open(cx);
    fixture.act(cx, |window, cx| {
        window.press("ctrl-a", cx);
        window.input("950", cx);
    });

    fixture.act(cx, |window, cx| window.press("enter", cx));
    assert_eq!(fixture.text(cx), "950");
    assert_eq!(
        fixture.sink.commands(),
        [MouseCommand::SetStageDpi(0, DpiStage { x: 950, y: 950 })]
    );

    fixture.change_model(cx, |model| {
        model.apply(MouseEvent::CommandFailed(MouseError::Timeout));
    });
    assert_eq!(fixture.text(cx), "400");
}

#[gpui_kit::test]
fn another_app_in_front_does_not_write_half_typed_text(cx: &mut TestAppContext) {
    let fixture = Fixture::open(cx);
    fixture.act(cx, |window, cx| {
        window.press("ctrl-a", cx);
        window.input("16", cx);
    });

    VisualTestContext::from_window(fixture.window.into(), cx).deactivate_window();
    cx.run_until_parked();

    assert!(fixture.sink.commands().is_empty());
}
