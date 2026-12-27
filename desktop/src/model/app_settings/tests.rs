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
    settings.report("failed".to_owned());

    settings.set_launch_at_login(true);

    assert_eq!(settings.error_text(), None);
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
