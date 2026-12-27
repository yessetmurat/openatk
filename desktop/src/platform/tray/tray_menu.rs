//! The menu of the tray icon. It is made once and changed in place: the system may be showing it,
//! and a pick in a menu that was replaced meanwhile gets lost.

use tray_icon::menu::accelerator::Accelerator;
use tray_icon::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};

use super::MenuResult;
use super::item_id::{OPEN_ID, QUIT_ID, target_id};
use crate::model::{MenuChoice, MenuEntry, MenuTarget, strings};

const NO_KEY: Option<Accelerator> = None;

/// The number of submenus the menu has while there is a mouse.
const SUBMENU_COUNT: usize = 3;

/// The menu of the tray icon.
pub(super) struct TrayMenu {
    menu: Menu,
    battery: MenuItem,
    separators: [PredefinedMenuItem; 2],
    submenus: [ChoiceMenu; SUBMENU_COUNT],
    /// Whether the lines about the mouse are in the menu.
    shows_mouse: bool,
}

impl TrayMenu {
    /// Makes the menu of an app without a mouse.
    pub(super) fn new() -> MenuResult<Self> {
        let menu = Menu::new();
        menu.append(&MenuItem::with_id(
            OPEN_ID,
            strings::OPEN_FULL_WINDOW,
            true,
            NO_KEY,
        ))?;
        menu.append(&MenuItem::with_id(QUIT_ID, strings::QUIT, true, NO_KEY))?;

        Ok(Self {
            menu,
            battery: MenuItem::new("", false, NO_KEY),
            separators: [
                PredefinedMenuItem::separator(),
                PredefinedMenuItem::separator(),
            ],
            submenus: std::array::from_fn(|_| ChoiceMenu::new()),
            shows_mouse: false,
        })
    }

    /// Returns the menu to give to the icon.
    pub(super) fn menu(&self) -> Menu {
        self.menu.clone()
    }

    /// Shows `entries`. The two last lines, which open the window and quit, never change.
    pub(super) fn show(&mut self, entries: &[MenuEntry]) -> MenuResult<()> {
        let mut submenus = self.submenus.iter_mut();
        let mut has_mouse = false;

        for entry in entries {
            match entry {
                MenuEntry::Info(title) => {
                    self.battery.set_text(title);
                    has_mouse = true;
                }
                MenuEntry::Submenu { title, items } => {
                    if let Some(submenu) = submenus.next() {
                        submenu.show(title, items)?;
                    }
                }
                MenuEntry::Separator | MenuEntry::OpenWindow | MenuEntry::Quit => {}
            }
        }

        self.set_shows_mouse(has_mouse)
    }

    fn set_shows_mouse(&mut self, shows_mouse: bool) -> MenuResult<()> {
        if shows_mouse == self.shows_mouse {
            return Ok(());
        }

        let [first, second] = &self.separators;
        let [stages, rates, profiles] = &self.submenus;
        let lines: [&dyn tray_icon::menu::IsMenuItem; 6] = [
            &self.battery,
            first,
            &stages.submenu,
            &rates.submenu,
            &profiles.submenu,
            second,
        ];

        for (position, line) in lines.into_iter().enumerate() {
            if shows_mouse {
                self.menu.insert(line, position)?;
            } else {
                self.menu.remove(line)?;
            }
        }

        self.shows_mouse = shows_mouse;

        Ok(())
    }
}

/// A submenu of checkable values.
struct ChoiceMenu {
    submenu: Submenu,
    items: Vec<(MenuTarget, CheckMenuItem)>,
}

impl ChoiceMenu {
    fn new() -> Self {
        Self {
            submenu: Submenu::new("", true),
            items: Vec::new(),
        }
    }

    fn show(&mut self, title: &str, choices: &[MenuChoice]) -> MenuResult<()> {
        self.submenu.set_text(title);

        // An item keeps its id, so from the first other target on the items are made again.
        let kept = self
            .items
            .iter()
            .zip(choices)
            .take_while(|((target, _), choice)| *target == choice.target)
            .count();

        for (_, item) in self.items.drain(kept..) {
            self.submenu.remove(&item)?;
        }

        for ((_, item), choice) in self.items.iter().zip(choices) {
            item.set_text(&choice.title);
            item.set_enabled(choice.is_enabled);
            item.set_checked(choice.is_checked);
        }

        for choice in &choices[kept..] {
            let item = CheckMenuItem::with_id(
                target_id(choice.target),
                &choice.title,
                choice.is_enabled,
                choice.is_checked,
                NO_KEY,
            );

            self.submenu.append(&item)?;
            self.items.push((choice.target, item));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests;
