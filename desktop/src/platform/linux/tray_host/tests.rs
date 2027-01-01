use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::mpsc::{Receiver, Sender};

use zbus::blocking::Connection;
use zbus::interface;

use super::*;
use crate::platform::linux::test_bus::TestBus;

const NAME: &str = "org.kde.StatusNotifierWatcher";
const PATH: &str = "/StatusNotifierWatcher";

/// What the program that collects the icons answers.
struct FakeWatcher {
    has_panel: Arc<AtomicBool>,
    on_look: Sender<()>,
}

#[interface(name = "org.kde.StatusNotifierWatcher")]
impl FakeWatcher {
    #[zbus(property)]
    fn is_status_notifier_host_registered(&self) -> bool {
        let has_panel = self.has_panel.load(Ordering::SeqCst);

        // Most tests do not look at this.
        let _ = self.on_look.send(());

        has_panel
    }
}

/// A desktop's tray: the program that collects the icons, with or without a panel for them.
struct FakeTray {
    connection: Connection,
    has_panel: Arc<AtomicBool>,
    /// One for each time the app asked whether there is a panel.
    looks: Receiver<()>,
}

impl FakeTray {
    fn start(bus: &TestBus, has_panel: bool) -> Self {
        let has_panel = Arc::new(AtomicBool::new(has_panel));
        let (on_look, looks) = mpsc::channel();
        let watcher = FakeWatcher {
            has_panel: has_panel.clone(),
            on_look,
        };

        let connection = Builder::address(bus.address())
            .unwrap()
            .serve_at(PATH, watcher)
            .unwrap()
            .name(NAME)
            .unwrap()
            .build()
            .unwrap();

        Self {
            connection,
            has_panel,
            looks,
        }
    }

    fn panel_comes(&self) {
        self.has_panel.store(true, Ordering::SeqCst);
        self.emit("StatusNotifierHostRegistered");
    }

    fn panel_goes(&self) {
        self.has_panel.store(false, Ordering::SeqCst);
        self.emit("StatusNotifierHostUnregistered");
    }

    fn emit(&self, signal: &str) {
        self.connection
            .emit_signal(None::<&str>, PATH, NAME, signal, &())
            .unwrap();
    }
}

/// Returns whether `bus` has a tray, and the changes after that.
fn watch(bus: &TestBus) -> (bool, Receiver<bool>) {
    let (sender, changes) = mpsc::channel();

    let has_tray = watch_on(Ok(bus.address()), move |has_tray| {
        // The test may have ended.
        let _ = sender.send(has_tray);
    });

    (has_tray, changes)
}

#[test]
fn a_tray_can_start_after_the_app() {
    let bus = TestBus::start();
    let (has_tray, changes) = watch(&bus);
    assert!(!has_tray);

    let _tray = FakeTray::start(&bus, true);

    assert_eq!(changes.recv(), Ok(true));
}

#[test]
fn icons_need_a_panel_that_shows_them() {
    let bus = TestBus::start();
    let tray = FakeTray::start(&bus, false);
    let (has_tray, changes) = watch(&bus);
    assert!(!has_tray);

    tray.panel_comes();
    assert_eq!(changes.recv(), Ok(true));

    tray.panel_goes();
    assert_eq!(changes.recv(), Ok(false));
}

#[test]
fn a_tray_that_restarts_goes_and_returns() {
    let bus = TestBus::start();
    let tray = FakeTray::start(&bus, true);
    let (has_tray, changes) = watch(&bus);
    assert!(has_tray);

    tray.connection.release_name(NAME).unwrap();
    assert_eq!(changes.recv(), Ok(false));

    tray.connection.request_name(NAME).unwrap();
    assert_eq!(changes.recv(), Ok(true));
}

#[test]
fn only_changes_are_reported() {
    let bus = TestBus::start();
    let tray = FakeTray::start(&bus, false);
    let (_, changes) = watch(&bus);

    tray.panel_comes();
    assert_eq!(changes.recv(), Ok(true));
    tray.looks.try_iter().for_each(drop);

    // A second panel changes nothing, so the next report is about the end of both.
    tray.panel_comes();
    tray.looks.recv().unwrap();
    tray.panel_goes();

    assert_eq!(changes.recv(), Ok(false));
}

#[test]
fn the_tray_goes_with_the_session_bus() {
    let bus = TestBus::start();
    let _tray = FakeTray::start(&bus, true);
    let (has_tray, changes) = watch(&bus);
    assert!(has_tray);

    drop(bus);

    assert_eq!(changes.recv(), Ok(false));
}

#[test]
fn without_a_session_bus_there_is_no_tray() {
    let folder = tempfile::tempdir().unwrap();
    let nobody = format!("unix:path={}", folder.path().join("bus").display());

    assert!(!watch_on(nobody.as_str().try_into(), |_| {}));
    assert!(!watch_on("no address".try_into(), |_| {}));
}
