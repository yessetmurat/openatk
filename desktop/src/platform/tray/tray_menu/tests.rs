use openatk_core::settings::PollingRate;
use tray_icon::menu::MenuItemKind;

use super::*;
use crate::model::menu_entries;
use crate::model::test_support::{sample_snapshot, stages};

/// The texts of the menu's lines, and of the items under a submenu with a mark on the checked one.
fn texts(menu: &TrayMenu) -> Vec<String> {
    menu.menu
        .items()
        .into_iter()
        .map(|line| match line {
            MenuItemKind::MenuItem(item) => item.text(),
            MenuItemKind::Submenu(submenu) => {
                let items: Vec<String> = submenu
                    .items()
                    .iter()
                    .filter_map(MenuItemKind::as_check_menuitem)
                    .map(|item| {
                        format!(
                            "{}{}",
                            if item.is_checked() { "*" } else { "" },
                            item.text()
                        )
                    })
                    .collect();

                format!("{} [{}]", submenu.text(), items.join(", "))
            }
            _ => "-".to_owned(),
        })
        .collect()
}

#[test]
fn the_lines_about_the_mouse_come_and_go() {
    let mut menu = TrayMenu::new().unwrap();
    let alone = ["Open full window", "Quit openatk"];
    assert_eq!(texts(&menu), alone);

    for _ in 0..2 {
        menu.show(&menu_entries(Some(&sample_snapshot()))).unwrap();
        assert_eq!(
            texts(&menu),
            [
                "Battery: 87%",
                "-",
                "DPI: 800 [400 DPI, *800 DPI, 1200 DPI, 1600 DPI]",
                "Polling: 250 Hz [125 Hz, *250 Hz, 500 Hz, 1000 Hz]",
                "Profile: 2 [Profile 1, *Profile 2, Profile 3, Profile 4]",
                "-",
                "Open full window",
                "Quit openatk",
            ]
        );

        menu.show(&menu_entries(None)).unwrap();
        assert_eq!(texts(&menu), alone);
    }
}

#[test]
fn a_change_keeps_the_items_that_are_shown() {
    let mut snapshot = sample_snapshot();
    let mut menu = TrayMenu::new().unwrap();
    menu.show(&menu_entries(Some(&snapshot))).unwrap();
    let shown = menu.submenus[0].items[1].1.clone();

    snapshot.stages = stages(&[400, 900]);
    snapshot.polling_rates = vec![PollingRate::Hz125, PollingRate::Hz500, PollingRate::Hz1000];
    snapshot.polling = PollingRate::Hz500;
    menu.show(&menu_entries(Some(&snapshot))).unwrap();

    assert_eq!(shown.text(), "900 DPI");
    let texts = texts(&menu);
    assert_eq!(texts[2], "DPI: 900 [400 DPI, *900 DPI]");
    assert_eq!(texts[3], "Polling: 500 Hz [125 Hz, *500 Hz, 1000 Hz]");
}

#[test]
fn showing_again_takes_back_the_check_of_a_pick() {
    let entries = menu_entries(Some(&sample_snapshot()));
    let mut menu = TrayMenu::new().unwrap();
    menu.show(&entries).unwrap();
    // The system checks a picked item by itself.
    menu.submenus[0].items[3].1.set_checked(true);

    menu.show(&entries).unwrap();

    assert_eq!(
        texts(&menu)[2],
        "DPI: 800 [400 DPI, *800 DPI, 1200 DPI, 1600 DPI]"
    );
}
