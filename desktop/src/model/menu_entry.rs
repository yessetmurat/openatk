//! The tray menu, worked out from the snapshot alone.

use openatk_core::device::MouseSnapshot;
use openatk_core::settings::PollingRate;

use crate::model::{BatteryDisplay, PickerChoice, strings};

/// What a pick in the menu selects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuTarget {
    /// The DPI stage at this index.
    Stage(usize),
    /// A polling rate.
    Rate(PollingRate),
    /// The profile at this index, counted from 0.
    Profile(u8),
}

/// A checkable menu item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuChoice {
    /// The item's text.
    pub title: String,
    /// What a pick selects.
    pub target: MenuTarget,
    /// Whether the mouse reports this as the current value.
    pub is_checked: bool,
    /// Whether the item can be picked.
    pub is_enabled: bool,
}

/// One line of the tray menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuEntry {
    /// Text that cannot be picked.
    Info(String),
    /// A submenu of checkable values, titled with the current one.
    Submenu {
        /// The submenu's text.
        title: String,
        /// Its items.
        items: Vec<MenuChoice>,
    },
    /// A line between groups.
    Separator,
    /// Opens the window.
    OpenWindow,
    /// Quits the app.
    Quit,
}

/// Returns the lines of the menu, in order. Without a mouse only opening the window and quitting
/// remain.
#[must_use]
pub fn menu_entries(snapshot: Option<&MouseSnapshot>) -> Vec<MenuEntry> {
    let app_entries = [MenuEntry::OpenWindow, MenuEntry::Quit];

    let Some(snapshot) = snapshot else {
        return app_entries.into();
    };

    let mouse_entries = [
        MenuEntry::Info(strings::battery_line(BatteryDisplay::from(snapshot))),
        MenuEntry::Separator,
        stages(snapshot),
        rates(snapshot),
        profiles(snapshot),
        MenuEntry::Separator,
    ];

    mouse_entries.into_iter().chain(app_entries).collect()
}

/// Returns the text under the pointer on the tray icon: the mouse and its battery.
#[must_use]
pub fn tooltip(snapshot: Option<&MouseSnapshot>) -> String {
    snapshot.map_or_else(
        || format!("{}: {}", strings::APP_NAME, strings::NOT_CONNECTED),
        |snapshot| {
            let battery = strings::battery(BatteryDisplay::from(snapshot));

            format!("{}: {battery}", snapshot.model_name)
        },
    )
}

fn stages(snapshot: &MouseSnapshot) -> MenuEntry {
    let current = usize::from(snapshot.current_stage);

    let items = snapshot
        .stages
        .iter()
        .enumerate()
        .map(|(index, stage)| MenuChoice {
            title: strings::dpi(stage),
            target: MenuTarget::Stage(index),
            is_checked: index == current,
            is_enabled: true,
        })
        .collect();

    MenuEntry::Submenu {
        title: strings::dpi_title(snapshot.stages.get(current)),
        items,
    }
}

/// The rates on offer, with the mouse's own among them if it is not one: it can be seen as the
/// current value but not picked.
fn rates(snapshot: &MouseSnapshot) -> MenuEntry {
    let items = PickerChoice::list(&snapshot.polling_rates, Some(snapshot.polling))
        .into_iter()
        .map(|choice| MenuChoice {
            title: strings::hertz(choice.value.hz()),
            target: MenuTarget::Rate(choice.value),
            is_checked: choice.value == snapshot.polling,
            is_enabled: choice.is_selectable,
        })
        .collect();

    MenuEntry::Submenu {
        title: strings::polling_title(snapshot.polling.hz()),
        items,
    }
}

fn profiles(snapshot: &MouseSnapshot) -> MenuEntry {
    let offered: Vec<u8> = (0..snapshot.profile_count).collect();

    let items = PickerChoice::list(&offered, Some(snapshot.profile))
        .into_iter()
        .map(|choice| MenuChoice {
            title: strings::profile(choice.value),
            target: MenuTarget::Profile(choice.value),
            is_checked: choice.value == snapshot.profile,
            is_enabled: choice.is_selectable,
        })
        .collect();

    MenuEntry::Submenu {
        title: strings::profile_title(snapshot.profile),
        items,
    }
}

#[cfg(test)]
mod tests;
