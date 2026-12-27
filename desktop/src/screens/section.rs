//! The sections of the window.

use crate::design_system::Icon;
use crate::model::strings;

/// A section of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Section {
    Performance,
    Buttons,
    Sensor,
    Settings,
}

impl Section {
    /// Every section, in the order of the navigation.
    pub(super) const ALL: [Self; 4] = [
        Self::Performance,
        Self::Buttons,
        Self::Sensor,
        Self::Settings,
    ];

    /// Returns the section's name.
    pub(super) fn title(self) -> &'static str {
        match self {
            Self::Performance => strings::PERFORMANCE,
            Self::Buttons => strings::BUTTONS,
            Self::Sensor => strings::SENSOR,
            Self::Settings => strings::SETTINGS,
        }
    }

    /// Returns the section's icon.
    pub(super) fn icon(self) -> Icon {
        match self {
            Self::Performance => Icon::Gauge,
            Self::Buttons => Icon::Mouse,
            Self::Sensor => Icon::Crosshair,
            Self::Settings => Icon::Settings,
        }
    }
}
