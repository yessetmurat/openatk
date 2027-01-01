//! The tray icon with its menu.

mod item_id;
mod tray_menu;

use std::error::Error;
use std::sync::Arc;

use async_channel::Sender;
use openatk_core::device::MouseSnapshot;
use tray_icon::menu::MenuEvent;
use tray_icon::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::model::{MenuTarget, menu_entries, strings, tooltip};
use crate::platform;
use tray_menu::TrayMenu;

type MenuResult<T> = Result<T, tray_icon::menu::Error>;

/// What the user asked for in the tray.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayEvent {
    /// The window is wanted.
    Open,
    /// A value was picked in a submenu.
    Pick(MenuTarget),
    /// The app has to end.
    Quit,
}

/// The icon in the tray; it goes when this is dropped.
pub struct Tray {
    icon: TrayIcon,
    menu: TrayMenu,
}

impl Tray {
    /// Puts the icon into the tray, showing `snapshot`. `app_id` stays the same from start to
    /// start, because a Linux desktop remembers by it whether the user hid the icon. What the user
    /// asks for goes to `events`, which has to be the same channel for every icon of the app: the
    /// process keeps the first handler it was given for clicks.
    ///
    /// # Errors
    /// Why the icon or its menu could not be made.
    pub fn new(
        app_id: &str,
        snapshot: Option<&MouseSnapshot>,
        events: Sender<TrayEvent>,
    ) -> Result<Self, Box<dyn Error>> {
        report_to(events);

        let mut menu = TrayMenu::new()?;
        menu.show(&menu_entries(snapshot))?;

        let icon = TrayIconBuilder::new()
            .with_id(app_id)
            .with_title(strings::APP_NAME)
            .with_icon(platform::program_icon()?)
            .with_tooltip(tooltip(snapshot))
            .with_menu(Box::new(menu.menu()))
            .with_menu_on_left_click(false)
            .build()?;

        Ok(Self { icon, menu })
    }

    /// Shows `snapshot` in the menu and the tooltip. It has to follow every pick too: the system
    /// checks a picked item by itself, before the mouse has confirmed anything.
    ///
    /// # Errors
    /// Why the menu could not be changed.
    pub fn show(&mut self, snapshot: Option<&MouseSnapshot>) -> Result<(), Box<dyn Error>> {
        self.menu.show(&menu_entries(snapshot))?;

        // This fails while the taskbar starts again; the next change tries again.
        let _ = self.icon.set_tooltip(Some(tooltip(snapshot)));

        Ok(())
    }
}

/// Sends clicks on the icon and picks in the menu to `events`.
fn report_to(events: Sender<TrayEvent>) {
    let menu_events = events.clone();

    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        if let Some(event) = item_id::event_of(event.id.as_ref()) {
            // This fails only while the app quits.
            let _ = menu_events.try_send(event);
        }
    })));

    TrayIconEvent::set_event_handler(Some(move |event| {
        let is_left_click = matches!(
            event,
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            }
        );

        if is_left_click {
            let _ = events.try_send(TrayEvent::Open);
        }
    }));
}
