//! What the client knows and decides, with no interface toolkit and no system calls.

mod app_settings;
mod battery_display;
mod button_request;
mod command_sink;
mod field_draft;
mod key_usage;
mod login_item;
mod menu_entry;
mod mouse_model;
mod picker_choice;
mod preferences;
pub mod strings;

#[cfg(test)]
pub mod test_support;

pub use app_settings::AppSettings;
pub use battery_display::BatteryDisplay;
pub use button_request::{ButtonChange, ButtonRequest};
pub use command_sink::CommandSink;
pub use field_draft::Field;
pub use key_usage::KeyModifiers;
pub use login_item::LoginItem;
pub use menu_entry::{MenuChoice, MenuEntry, MenuTarget, menu_entries, tooltip};
pub use mouse_model::MouseModel;
pub use picker_choice::PickerChoice;
pub use preferences::Preferences;
