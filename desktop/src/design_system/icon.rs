//! The icon set: line icons on a 20 point grid, from the PassVault set or drawn like it.

use gpui_kit::{Hsla, Pixels, Styled, Svg, svg};

/// Declares every icon with its file name.
macro_rules! icons {
    ($($name:ident => $file:literal),+ $(,)?) => {
        /// A bundled icon.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Icon {
            $(#[doc = concat!("The icon `", $file, "`.")] $name),+
        }

        impl Icon {
            /// Returns the icon with this asset path.
            #[must_use]
            pub fn from_path(path: &str) -> Option<Self> {
                match path {
                    $(concat!("icons/", $file, ".svg") => Some(Self::$name),)+
                    _ => None,
                }
            }

            /// Returns the contents of the icon file.
            #[must_use]
            pub fn bytes(self) -> &'static [u8] {
                match self {
                    $(Self::$name => {
                        include_bytes!(concat!("../../assets/icons/", $file, ".svg"))
                    }),+
                }
            }

            fn path(self) -> &'static str {
                match self {
                    $(Self::$name => concat!("icons/", $file, ".svg")),+
                }
            }
        }
    };
}

icons! {
    ChevronDown => "chevron-down",
    Close => "close",
    Crosshair => "crosshair",
    Gauge => "gauge",
    Minus => "minus",
    Mouse => "mouse",
    Plus => "plus",
    Settings => "settings",
    Warning => "warning",
}

impl Icon {
    /// Draws the icon as a square.
    #[must_use]
    pub fn draw(self, side: Pixels, color: Hsla) -> Svg {
        svg()
            .path(self.path())
            .size(side)
            .flex_none()
            .text_color(color)
    }
}
