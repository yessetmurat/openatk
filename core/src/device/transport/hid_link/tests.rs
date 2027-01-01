use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;

use hidapi::HidError;
use tempfile::NamedTempFile;

use super::*;

fn refused() -> HidError {
    HidError::HidApiError {
        message: "Failed to open a device with path".to_owned(),
    }
}

fn file_with_mode(mode: u32) -> NamedTempFile {
    let file = NamedTempFile::new().unwrap();
    fs::set_permissions(file.path(), Permissions::from_mode(mode)).unwrap();

    file
}

#[test]
fn a_device_file_the_user_cannot_open_is_access_denied() {
    let file = file_with_mode(0o000);

    assert_eq!(open_error(file.path(), refused()), MouseError::AccessDenied);
}

#[test]
fn a_readable_file_keeps_the_link_error() {
    let file = file_with_mode(0o600);

    assert!(matches!(
        open_error(file.path(), refused()),
        MouseError::Link(_)
    ));
}

#[test]
fn a_missing_file_keeps_the_link_error() {
    assert!(matches!(
        open_error(Path::new("/nonexistent"), refused()),
        MouseError::Link(_)
    ));
}
