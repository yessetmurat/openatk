use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use tempfile::TempDir;

use super::*;

const PROGRAM: &str = "/usr/bin/openatk";

/// The autostart folder of a user, which is not there yet.
fn folder_of(home: &TempDir) -> PathBuf {
    home.path().join("config").join("autostart")
}

/// The entry of `program` in that folder.
fn launch_of(program: impl AsRef<Path>, home: &TempDir) -> LaunchAtLogin {
    LaunchAtLogin {
        folder: Some(folder_of(home)),
        program: Some(program.as_ref().to_owned()),
        argument: "--in-tray",
    }
}

#[test]
fn the_entry_starts_the_program_and_goes_when_turned_off() {
    let home = tempfile::tempdir().unwrap();
    let launch = launch_of(PROGRAM, &home);
    let file = folder_of(&home).join("app.openatk.desktop");
    assert!(!launch.is_enabled());

    launch.set_enabled(true).unwrap();
    assert!(launch.is_enabled());
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=openatk\n\
         Exec=\"/usr/bin/openatk\" --in-tray\n"
    );

    launch.set_enabled(false).unwrap();
    launch.set_enabled(false).unwrap();
    assert!(!launch.is_enabled());
    assert!(!file.exists());
}

#[test]
fn a_path_stands_in_quotes_as_it_is() {
    let home = tempfile::tempdir().unwrap();

    for program in ["/opt/my app/openatk", "/opt/программы/a=b/openatk"] {
        let launch = launch_of(program, &home);

        launch.set_enabled(true).unwrap();

        let entry = fs::read_to_string(folder_of(&home).join(ENTRY)).unwrap();
        let command = entry.lines().last().unwrap();
        assert_eq!(command, format!("Exec=\"{program}\" --in-tray"));
        assert!(launch.is_enabled());
    }
}

#[test]
fn a_path_the_desktop_cannot_start_is_refused() {
    let refused = [
        ('%', "%"),
        ('"', "\""),
        ('$', "$"),
        ('`', "`"),
        ('\\', "\\"),
        ('\'', "'"),
        ('\n', "\\n"),
        ('\t', "\\t"),
    ];

    for (character, name) in refused {
        let home = tempfile::tempdir().unwrap();
        let launch = launch_of(format!("/opt/a{character}b/openatk"), &home);

        let error = launch.set_enabled(true).unwrap_err();

        assert_eq!(error.to_string(), strings::login_path_refused(name));
        assert!(!folder_of(&home).exists());
        assert!(!launch.is_enabled());
    }
}

#[test]
fn an_entry_goes_even_when_the_path_is_refused() {
    let home = tempfile::tempdir().unwrap();
    launch_of(PROGRAM, &home).set_enabled(true).unwrap();
    let launch = launch_of("/opt/100%/openatk", &home);

    launch.set_enabled(false).unwrap();

    assert!(!folder_of(&home).join(ENTRY).exists());
}

#[test]
fn a_changed_entry_does_not_count() {
    let home = tempfile::tempdir().unwrap();
    let launch = launch_of(PROGRAM, &home);
    launch.set_enabled(true).unwrap();
    let file = folder_of(&home).join(ENTRY);
    let entry = fs::read_to_string(&file).unwrap();

    fs::write(&file, format!("{entry}Hidden=true\n")).unwrap();
    assert!(!launch.is_enabled());

    launch.set_enabled(true).unwrap();
    assert!(launch.is_enabled());
}

#[test]
fn the_entry_of_another_copy_does_not_count() {
    let home = tempfile::tempdir().unwrap();
    launch_of("/opt/openatk", &home).set_enabled(true).unwrap();

    assert!(!launch_of(PROGRAM, &home).is_enabled());
}

#[test]
fn a_path_that_is_not_text_is_refused() {
    let home = tempfile::tempdir().unwrap();
    let launch = launch_of(OsStr::from_bytes(b"/opt/\xff/openatk"), &home);

    let error = launch.set_enabled(true).unwrap_err();

    assert_eq!(error.to_string(), strings::LOGIN_PATH_UNKNOWN);
    assert!(!launch.is_enabled());
}

#[test]
fn without_a_known_folder_or_program_it_stays_off() {
    let home = tempfile::tempdir().unwrap();
    let no_folder = LaunchAtLogin {
        folder: None,
        ..launch_of(PROGRAM, &home)
    };
    let no_program = LaunchAtLogin {
        program: None,
        ..launch_of(PROGRAM, &home)
    };

    for launch in [no_folder, no_program] {
        let error = launch.set_enabled(true).unwrap_err();

        assert_eq!(error.to_string(), strings::LOGIN_PATH_UNKNOWN);
        assert!(!launch.is_enabled());
        launch.set_enabled(false).unwrap();
    }
}
