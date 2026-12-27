//! The bundled typeface.

use std::borrow::Cow;

use gpui_kit::App;

/// Family name of the bundled typeface.
pub const FAMILY: &str = "IBM Plex Sans";

/// Makes the bundled typeface available to every window.
///
/// # Errors
/// Why the text system refused the font files.
pub fn load(cx: &App) -> gpui_kit::Result<()> {
    cx.text_system().add_fonts(vec![
        Cow::Borrowed(include_bytes!("../../assets/fonts/IBMPlexSans-Regular.ttf")),
        Cow::Borrowed(include_bytes!(
            "../../assets/fonts/IBMPlexSans-SemiBold.ttf"
        )),
    ])
}
