//! The program's icon, for the tray.

use std::error::Error;

use tray_icon::Icon;

/// The number of the program's icon resource, which `build.rs` links.
const ICON_RESOURCE: u16 = 1;

/// Returns the program's icon.
///
/// # Errors
/// Why the resource could not be loaded.
pub fn program_icon() -> Result<Icon, Box<dyn Error>> {
    Ok(Icon::from_resource(ICON_RESOURCE, None)?)
}
