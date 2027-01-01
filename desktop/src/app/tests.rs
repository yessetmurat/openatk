use super::*;
use crate::model::test_support::{FakeLoginItem, preferences_in};

/// Returns whether a start at login brings up the window, with these settings and with the icon
/// shown or not.
fn login_start(is_icon_shown: bool, prepare: impl FnOnce(&mut AppSettings)) -> bool {
    let folder = tempfile::tempdir().unwrap();
    let login_item = Box::new(FakeLoginItem::default());
    let mut settings = AppSettings::new(preferences_in(folder.path()), login_item);
    prepare(&mut settings);

    // A start by the user brings up the window in every case.
    assert!(starts_with_window(false, is_icon_shown, &settings));

    starts_with_window(true, is_icon_shown, &settings)
}

#[test]
fn a_login_start_stays_in_the_tray() {
    assert!(!login_start(true, |_| {}));
}

#[test]
fn a_login_start_waits_for_a_tray_that_is_not_there_yet() {
    assert!(!login_start(false, |settings| settings.set_has_tray_host(false)));
}

#[test]
fn a_login_start_opens_the_window_when_the_icon_could_not_be_made() {
    assert!(login_start(false, |_| {}));
}

#[test]
fn a_login_start_opens_the_window_when_no_icon_is_wanted() {
    assert!(login_start(false, |settings| settings.set_tray_icon(false)));
    assert!(login_start(false, |settings| {
        settings.set_tray_icon(false);
        settings.set_has_tray_host(false);
    }));
}
