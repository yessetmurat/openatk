use openatk_core::settings::DpiStage;

use super::*;
use crate::model::test_support::sample_snapshot;

/// An item as its title, its check and whether it is enabled.
type Item = (String, bool, bool);

/// The title and the items of each submenu.
fn submenus(snapshot: &MouseSnapshot) -> Vec<(String, Vec<Item>)> {
    menu_entries(Some(snapshot))
        .into_iter()
        .filter_map(|entry| match entry {
            MenuEntry::Submenu { title, items } => Some((
                title,
                items
                    .into_iter()
                    .map(|item| (item.title, item.is_checked, item.is_enabled))
                    .collect(),
            )),
            _ => None,
        })
        .collect()
}

fn item(title: &str, is_checked: bool) -> Item {
    (title.to_owned(), is_checked, true)
}

#[test]
fn without_a_mouse_only_open_and_quit_remain() {
    assert_eq!(menu_entries(None), [MenuEntry::OpenWindow, MenuEntry::Quit]);
}

#[test]
fn the_menu_starts_with_the_battery() {
    let mut snapshot = sample_snapshot();

    let percent = menu_entries(Some(&snapshot)).remove(0);
    snapshot.on_cable = true;
    let charging = menu_entries(Some(&snapshot)).remove(0);

    assert_eq!(percent, MenuEntry::Info("Battery: 87%".to_owned()));
    assert_eq!(charging, MenuEntry::Info("Battery: Charging".to_owned()));
}

#[test]
fn submenus_show_and_check_the_current_values() {
    let submenus = submenus(&sample_snapshot());

    assert_eq!(
        submenus,
        [
            (
                "DPI: 800".to_owned(),
                vec![
                    item("400 DPI", false),
                    item("800 DPI", true),
                    item("1200 DPI", false),
                    item("1600 DPI", false),
                ]
            ),
            (
                "Polling: 250 Hz".to_owned(),
                vec![
                    item("125 Hz", false),
                    item("250 Hz", true),
                    item("500 Hz", false),
                    item("1000 Hz", false),
                ]
            ),
            (
                "Profile: 2".to_owned(),
                vec![
                    item("Profile 1", false),
                    item("Profile 2", true),
                    item("Profile 3", false),
                    item("Profile 4", false),
                ]
            ),
        ]
    );
}

#[test]
fn values_the_mouse_does_not_offer_are_checked_and_disabled() {
    let mut snapshot = sample_snapshot();
    snapshot.polling = PollingRate::Hz8000;
    snapshot.profile = 255;

    let submenus = submenus(&snapshot);

    assert_eq!(submenus[1].0, "Polling: 8000 Hz");
    assert_eq!(submenus[1].1[4], ("8000 Hz".to_owned(), true, false));
    assert_eq!(submenus[2].0, "Profile: 256");
    assert_eq!(submenus[2].1[4], ("Profile 256".to_owned(), true, false));
}

#[test]
fn unusual_stages_have_titles() {
    let mut split = sample_snapshot();
    split.stages[1] = DpiStage { x: 400, y: 800 };
    let mut outside = sample_snapshot();
    outside.current_stage = 9;

    assert_eq!(submenus(&split)[0].0, "DPI: 400 / 800");
    assert_eq!(submenus(&outside)[0].0, "DPI: --");
}

#[test]
fn the_tooltip_names_the_mouse_and_its_battery() {
    assert_eq!(tooltip(Some(&sample_snapshot())), "Sample Mouse: 87%");
    assert_eq!(tooltip(None), "openatk: Mouse not connected");
}
