//! The ids of the menu's items, which come back with a pick.

use openatk_core::settings::PollingRate;

use super::TrayEvent;
use crate::model::MenuTarget;

/// The item that opens the window.
pub(super) const OPEN_ID: &str = "open";

/// The item that quits the app.
pub(super) const QUIT_ID: &str = "quit";

/// Returns the id of the item that selects `target`.
pub(super) fn target_id(target: MenuTarget) -> String {
    match target {
        MenuTarget::Stage(index) => format!("stage:{index}"),
        MenuTarget::Rate(rate) => format!("rate:{}", rate.hz()),
        MenuTarget::Profile(index) => format!("profile:{index}"),
    }
}

/// Returns what the item with this id asks for.
pub(super) fn event_of(id: &str) -> Option<TrayEvent> {
    match id {
        OPEN_ID => return Some(TrayEvent::Open),
        QUIT_ID => return Some(TrayEvent::Quit),
        _ => {}
    }

    let (kind, value) = id.split_once(':')?;

    let target = match kind {
        "stage" => MenuTarget::Stage(value.parse().ok()?),
        "rate" => MenuTarget::Rate(PollingRate::from_hz(value.parse().ok()?)?),
        "profile" => MenuTarget::Profile(value.parse().ok()?),
        _ => return None,
    };

    Some(TrayEvent::Pick(target))
}

#[cfg(test)]
mod tests;
