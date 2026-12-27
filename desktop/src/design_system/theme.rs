//! The theme in use, shared through GPUI's globals.

use gpui_kit::base;
use gpui_kit::{App, Global, WindowAppearance};

use crate::design_system::tokens::Colors;

struct Theme(Colors);

impl Global for Theme {}

/// Draws every window for `appearance` from now on.
pub fn set_appearance(appearance: WindowAppearance, cx: &mut App) {
    let colors = Colors::for_appearance(appearance);

    // Text fields take their colours from the toolkit's own theme.
    let base_colors = &mut base::Theme::global_mut(cx).tokens.colors;
    base_colors.foreground = colors.text;
    base_colors.muted_foreground = colors.muted;
    base_colors.surface = colors.card;
    base_colors.selection = colors.accent_soft;

    cx.set_global(Theme(colors));
}

/// Returns the colours in use.
///
/// # Panics
/// When called before [`set_appearance`].
#[must_use]
pub fn colors(cx: &App) -> Colors {
    cx.global::<Theme>().0
}
