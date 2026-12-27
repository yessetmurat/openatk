//! What to show for the battery.

use openatk_core::device::MouseSnapshot;

/// The battery as shown to the user. On the cable the mouse reports an inflated percent, so a
/// charging or cabled mouse shows no number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatteryDisplay {
    /// The mouse charges.
    Charging,
    /// The charge, 0 to 100.
    Percent(u8),
}

impl From<&MouseSnapshot> for BatteryDisplay {
    fn from(snapshot: &MouseSnapshot) -> Self {
        if snapshot.battery.charging || snapshot.on_cable {
            Self::Charging
        } else {
            Self::Percent(snapshot.battery.percent)
        }
    }
}
