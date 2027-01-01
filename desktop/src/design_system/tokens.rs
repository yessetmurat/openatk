//! The values the client draws with. The colours, type sizes, spacing and radii are those of the
//! PassVault design system (`design/tokens.json`), under the same names.

use gpui_kit::{FontWeight, Hsla, Pixels, WindowAppearance, px, rgba};

/// Colours of one theme.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Colors {
    /// Behind the content of a window.
    pub background: Hsla,
    /// Behind the navigation.
    pub rail: Hsla,
    /// Behind a card and a floating list.
    pub card: Hsla,
    /// Behind a control under the pointer, and behind a selected entry.
    pub hover: Hsla,
    /// Edges and separators.
    pub line: Hsla,
    /// Text.
    pub text: Hsla,
    /// Text and icons of less weight.
    pub muted: Hsla,
    /// The current choice and the keyboard focus.
    pub accent: Hsla,
    /// Behind selected text.
    pub accent_soft: Hsla,
    /// Text about a failure.
    pub danger: Hsla,
    /// Behind an action that can do harm.
    pub danger_fill: Hsla,
    /// Text and marks on a filled control.
    pub on_fill: Hsla,
    /// Over the window behind a dialog.
    pub scrim: Hsla,
}

impl Colors {
    /// Returns the colours for a window of this appearance.
    #[must_use]
    pub fn for_appearance(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self::light(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::dark(),
        }
    }

    fn light() -> Self {
        Self {
            background: color(0xfdfc_fbff),
            rail: color(0xf4f2_efff),
            card: color(0xffff_ffff),
            hover: color(0xebe8_e3ff),
            line: color(0xe2de_d8ff),
            text: color(0x1f1d_1aff),
            muted: color(0x716c_64ff),
            accent: color(0x4f46_c8ff),
            accent_soft: color(0x4f46_c81a),
            danger: color(0xc846_3aff),
            danger_fill: color(0xc846_3aff),
            on_fill: color(0xffff_ffff),
            scrim: color(0x0000_0040),
        }
    }

    fn dark() -> Self {
        Self {
            background: color(0x1d1c_1aff),
            rail: color(0x1615_13ff),
            card: color(0x2523_21ff),
            hover: color(0x2d2b_28ff),
            line: color(0x312e_2bff),
            text: color(0xebe8_e3ff),
            muted: color(0x9a94_8bff),
            accent: color(0x7d76_f0ff),
            accent_soft: color(0x7d76_f028),
            danger: color(0xe557_4eff),
            danger_fill: color(0xcf46_3cff),
            on_fill: color(0xffff_ffff),
            scrim: color(0x0000_0073),
        }
    }
}

fn color(rgba_value: u32) -> Hsla {
    rgba(rgba_value).into()
}

/// Size of body text.
pub const BODY_TEXT: Pixels = px(13.);
/// Size of secondary text.
pub const SECONDARY_TEXT: Pixels = px(11.5);
/// Weight of titles. The medium weight of the system is not bundled.
pub const TITLE_WEIGHT: FontWeight = FontWeight::SEMIBOLD;

/// Opacity of a control that cannot be used now.
pub const DISABLED_OPACITY: f32 = 0.4;

/// Spacing, from the smallest step to the largest.
pub mod space {
    use gpui_kit::{Pixels, px};

    /// 2 points.
    pub const HAIR: Pixels = px(2.);
    /// 4 points.
    pub const XXS: Pixels = px(4.);
    /// 6 points.
    pub const XS: Pixels = px(6.);
    /// 8 points.
    pub const S: Pixels = px(8.);
    /// 10 points.
    pub const M: Pixels = px(10.);
    /// 12 points.
    pub const L: Pixels = px(12.);
    /// 16 points.
    pub const XXL: Pixels = px(16.);
    /// 20 points.
    pub const XXXL: Pixels = px(20.);
}

/// Corner radii.
pub mod radius {
    use gpui_kit::{Pixels, px};

    /// Of a small control.
    pub const SMALL: Pixels = px(5.);
    /// Of a row and a control.
    pub const ROW: Pixels = px(8.);
    /// Of a card.
    pub const CARD: Pixels = px(10.);
    /// Of a dialog.
    pub const SHEET: Pixels = px(14.);
}

/// Sizes of parts that have one.
pub mod size {
    use gpui_kit::{Pixels, Size, px, size};

    /// The content of the main window.
    pub const WINDOW: Size<Pixels> = size(px(800.), px(540.));
    /// Width of the navigation.
    pub const RAIL: Pixels = px(170.);
    /// An icon in the navigation.
    pub const RAIL_ICON: Pixels = px(18.);
    /// Height of the header.
    pub const HEADER: Pixels = px(48.);
    /// Least height of a row in a card.
    pub const ROW: Pixels = px(42.);
    /// Height of a control in a row.
    pub const CONTROL: Pixels = px(28.);
    /// An icon in a control.
    pub const BUTTON_ICON: Pixels = px(14.);
    /// The chevron of a control that opens a list.
    pub const MENU_CHEVRON: Pixels = px(10.);
    /// Width of a numeric field.
    pub const NUMBER_FIELD: Pixels = px(80.);
    /// Width of a switch.
    pub const SWITCH_WIDTH: Pixels = px(35.);
    /// Height of a switch.
    pub const SWITCH_HEIGHT: Pixels = px(20.);
    /// The mark of a radio button.
    pub const RADIO: Pixels = px(16.);
    /// Greatest height of a floating list before it scrolls.
    pub const LIST_MAX_HEIGHT: Pixels = px(300.);
    /// Width of a dialog.
    pub const DIALOG: Pixels = px(340.);
    /// Width of the scrollbar.
    pub const SCROLLBAR: Pixels = px(8.);
}
