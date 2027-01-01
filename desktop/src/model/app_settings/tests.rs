use super::*;
use crate::model::test_support::{FakeLoginItem, preferences_in};

#[test]
fn launch_at_login_shows_the_state_of_the_system() {
    let folder = tempfile::tempdir().unwrap();
    let item = FakeLoginItem::default();
    let mut settings = AppSettings::new(preferences_in(folder.path()), Box::new(item.clone()));

    settings.set_launch_at_login(true);
    assert!(settings.launches_at_login());

    item.refuse_changes(true);
    settings.set_launch_at_login(false);
    assert!(settings.launches_at_login());
    assert!(settings.error_text().is_some());
}

#[test]
fn a_change_that_works_clears_the_error() {
    let folder = tempfile::tempdir().unwrap();
    let item = FakeLoginItem::default();
    let mut settings = AppSettings::new(preferences_in(folder.path()), Box::new(item));
    settings.set_capture_failure(Some("failed".to_owned()));

    settings.set_launch_at_login(true);

    assert_eq!(settings.error_text(), None);
}

#[test]
fn what_works_again_clears_only_its_own_error() {
    let setters: [fn(&mut AppSettings, Option<String>); 2] = [
        AppSettings::set_tray_failure,
        AppSettings::set_capture_failure,
    ];

    for (own, other) in [(0, 1), (1, 0)] {
        let folder = tempfile::tempdir().unwrap();
        let item = FakeLoginItem::default();
        let mut settings = AppSettings::new(preferences_in(folder.path()), Box::new(item));

        setters[own](&mut settings, Some("failed".to_owned()));
        setters[other](&mut settings, None);
        assert_eq!(settings.error_text(), Some("failed"));

        setters[own](&mut settings, None);
        assert_eq!(settings.error_text(), None);
    }
}

#[test]
fn the_tray_icon_is_a_saved_choice() {
    let folder = tempfile::tempdir().unwrap();
    let item = FakeLoginItem::default();
    let mut settings = AppSettings::new(preferences_in(folder.path()), Box::new(item));
    assert!(settings.tray_icon());

    settings.set_tray_icon(false);

    assert!(!settings.tray_icon());
    assert_eq!(settings.error_text(), None);
}

#[test]
fn what_needs_a_tray_follows_the_tray() {
    // A tray, launch at login; then the icon is shown, can be chosen, launch at login can change.
    let cases = [
        ((true, false), (true, true, true)),
        ((true, true), (true, true, true)),
        ((false, false), (false, false, false)),
        ((false, true), (false, false, true)),
    ];

    for ((has_tray, launches_at_login), expected) in cases {
        let folder = tempfile::tempdir().unwrap();
        let item = FakeLoginItem::default();
        let mut settings = AppSettings::new(preferences_in(folder.path()), Box::new(item));
        settings.set_launch_at_login(launches_at_login);

        settings.set_has_tray_host(has_tray);

        let answers = (
            settings.shows_tray_icon(),
            settings.can_change_tray_icon(),
            settings.can_change_launch_at_login(),
        );
        assert_eq!(settings.has_tray_host(), has_tray);
        assert_eq!(answers, expected, "{has_tray}, {launches_at_login}");
    }
}

#[test]
fn the_choice_of_the_icon_outlives_the_tray() {
    let folder = tempfile::tempdir().unwrap();
    let item = FakeLoginItem::default();
    let mut settings = AppSettings::new(preferences_in(folder.path()), Box::new(item));
    assert!(settings.has_tray_host());

    settings.set_has_tray_host(false);
    assert!(settings.tray_icon());
    assert!(!settings.shows_tray_icon());

    settings.set_has_tray_host(true);
    assert!(settings.shows_tray_icon());
}

#[test]
fn an_unwanted_icon_is_not_shown() {
    let folder = tempfile::tempdir().unwrap();
    let item = FakeLoginItem::default();
    let mut settings = AppSettings::new(preferences_in(folder.path()), Box::new(item));

    settings.set_tray_icon(false);

    assert!(!settings.shows_tray_icon());
    assert!(settings.can_change_tray_icon());
}
