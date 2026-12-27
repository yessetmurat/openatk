use super::*;

/// A key of its own for the test, removed at the end.
struct TestKey(&'static str);

impl Drop for TestKey {
    fn drop(&mut self) {
        let _ = CURRENT_USER.remove_tree(self.0);
    }
}

#[test]
fn the_entry_starts_this_program_and_goes_when_turned_off() {
    let key = TestKey(r"Software\openatk-test-launch-at-login");
    let launch = LaunchAtLogin {
        key: key.0.to_owned(),
        argument: "--in-tray",
    };

    assert!(!launch.is_enabled());

    launch.set_enabled(true).unwrap();
    let stored = CURRENT_USER.open(key.0).unwrap().get_string(ENTRY).unwrap();
    assert!(launch.is_enabled());
    assert!(stored.starts_with('"') && stored.ends_with("\" --in-tray"));

    launch.set_enabled(false).unwrap();
    launch.set_enabled(false).unwrap();
    assert!(!launch.is_enabled());
}

#[test]
fn the_entry_of_another_copy_does_not_count() {
    let key = TestKey(r"Software\openatk-test-other-copy");
    let launch = LaunchAtLogin {
        key: key.0.to_owned(),
        argument: "--in-tray",
    };
    let other = CURRENT_USER.create(key.0).unwrap();
    other
        .set_string(ENTRY, "\"C:\\other\\openatk.exe\"")
        .unwrap();

    assert!(!launch.is_enabled());
}
