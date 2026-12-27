//! Pictures compiled into the program.

use std::borrow::Cow;

use gpui_kit::{AssetSource, Result, SharedString};

use crate::design_system::Icon;

/// Serves the bundled icons to GPUI.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(Icon::from_path(path).map(|icon| Cow::Borrowed(icon.bytes())))
    }

    fn list(&self, _: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}
