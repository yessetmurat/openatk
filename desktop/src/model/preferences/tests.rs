use super::*;

#[test]
fn the_tray_icon_is_on_by_default_and_with_a_damaged_file() {
    let folder = tempfile::tempdir().unwrap();
    let damaged = folder.path().join("damaged.json");
    fs::write(&damaged, "{\"tray_icon\": maybe").unwrap();

    assert!(Preferences::load(&folder.path().join("missing.json")).tray_icon());
    assert!(Preferences::load(&damaged).tray_icon());
}

#[test]
fn the_choice_is_kept_in_a_folder_made_for_it() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("openatk").join("preferences.json");

    Preferences::load(&path).set_tray_icon(false).unwrap();

    assert!(!Preferences::load(&path).tray_icon());
}

#[test]
fn a_choice_that_cannot_be_saved_holds_for_this_run() {
    let folder = tempfile::tempdir().unwrap();
    let mut preferences = Preferences::load(folder.path());

    let saved = preferences.set_tray_icon(false);

    assert!(saved.is_err());
    assert!(!preferences.tray_icon());
}
