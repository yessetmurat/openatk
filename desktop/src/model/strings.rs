//! All user-facing text, in one place so another language can be added.

use openatk_core::settings::{
    Button, ButtonAction, DpiAction, DpiStage, MouseAction, ProfileAction, WheelAction,
};

use crate::model::BatteryDisplay;

/// The application name.
pub const APP_NAME: &str = "openatk";
/// The Performance section.
pub const PERFORMANCE: &str = "Performance";
/// The Buttons section.
pub const BUTTONS: &str = "Buttons";
/// The Sensor section.
pub const SENSOR: &str = "Sensor";
/// The Settings section.
pub const SETTINGS: &str = "Settings";
/// Shown in place of the mouse's name when none can be reached.
pub const NOT_CONNECTED: &str = "Mouse not connected";
/// Shown while the mouse charges.
pub const CHARGING: &str = "Charging";
/// Names the profile picker.
pub const PROFILE_LABEL: &str = "Profile";
/// Label of the polling rate picker.
pub const POLLING_RATE: &str = "Polling rate";
/// Title of the DPI stages group.
pub const DPI_STAGES: &str = "DPI stages";
/// Label of the stage count stepper.
pub const STAGE_COUNT: &str = "Number of stages";
/// Names the button that removes a stage.
pub const FEWER_STAGES: &str = "Remove a stage";
/// Names the button that adds a stage.
pub const MORE_STAGES: &str = "Add a stage";
/// Stands in for a value that cannot be read.
pub const NO_VALUE: &str = "--";
/// Menu item that brings up the window.
pub const OPEN_FULL_WINDOW: &str = "Open full window";
/// Menu item that quits the app.
pub const QUIT: &str = "Quit openatk";
/// Label of the tray icon toggle.
pub const SHOW_TRAY_ICON: &str = "Show tray icon";
/// Shown under the settings that need a tray while the desktop has none.
pub const NO_TRAY: &str = "This desktop has no tray. openatk runs only while its window is open.";
/// Label of the app version.
pub const VERSION: &str = "Version";
/// Label of the mouse's firmware version.
pub const FIRMWARE: &str = "Firmware";
/// Label of the dongle's firmware version.
pub const DONGLE_FIRMWARE: &str = "Dongle firmware";
/// Label of the launch at login toggle.
pub const LAUNCH_AT_LOGIN: &str = "Launch at login";
/// Shown in place of a setting the mouse did not report.
pub const UNKNOWN: &str = "Unknown";
/// Label of the lift-off picker.
pub const LIFT_OFF: &str = "Lift-off distance";
/// Label of the debounce picker.
pub const DEBOUNCE: &str = "Debounce time";
/// Warns about a low debounce time.
pub const DEBOUNCE_WARNING: &str = "Below 4 ms, a single click can register as two.";
/// Label of the motion sync toggle.
pub const MOTION_SYNC: &str = "Motion sync";
/// Label of the linear correction toggle.
pub const LINEAR_CORRECTION: &str = "Linear correction";
/// Label of the ripple control toggle.
pub const RIPPLE_CONTROL: &str = "Ripple control";
/// Label of the sensor angle row.
pub const ANGLE: &str = "Sensor angle";
/// The unit beside the angle field.
pub const DEGREE_SIGN: &str = "°";
/// Label of the sleep picker.
pub const SLEEP_TIMER: &str = "Sleep timer";
/// Label of the far distance toggle.
pub const FAR_DISTANCE: &str = "Far distance mode";
/// Shown for a shortcut whose keys the mouse did not report in an editable shape.
pub const UNKNOWN_SHORTCUT: &str = "Unknown shortcut";
/// Prompt while a key is being captured.
pub const PRESS_KEY: &str = "Press a key, Esc to cancel";
/// Button that opens the capture again.
pub const CHANGE_KEY: &str = "Change key";
/// Shown when the pressed key has no mouse usage.
pub const UNMAPPED_KEY: &str = "That key cannot be set on the mouse.";
/// Shown when more than two modifiers are held.
pub const TOO_MANY_MODIFIERS: &str = "Use at most two modifier keys.";
/// Title of the left-click warning.
pub const LOSES_PRIMARY_CLICK_TITLE: &str = "No button will left-click";
/// Body of the left-click warning.
pub const LOSES_PRIMARY_CLICK_MESSAGE: &str =
    "This was the only left-click button. Without one, you may not be able to click.";
/// Confirms the warned change.
pub const CHANGE_ANYWAY: &str = "Change anyway";
/// Cancels a warned change.
pub const CANCEL: &str = "Cancel";
/// Names the button that closes the window.
pub const CLOSE: &str = "Close";

/// Why launch at login could not be changed.
#[must_use]
pub fn launch_at_login_failed(reason: &str) -> String {
    format!("Could not change launch at login: {reason}")
}

/// Why an app cannot be started at login: the system does not tell where the app or the entry for
/// it is, or the app's path cannot be written down.
#[cfg(target_os = "linux")]
pub const LOGIN_PATH_UNKNOWN: &str = "the path of openatk, or of the folder for programs \
     started at login, is not known or not valid text";

/// Why an app cannot be started at login: desktops do not start a path with this character.
#[cfg(target_os = "linux")]
#[must_use]
pub fn login_path_refused(character: &str) -> String {
    format!(
        "the path of openatk holds a character that programs started at login cannot have: \
         {character}"
    )
}

/// Why the preferences could not be saved.
#[must_use]
pub fn preferences_not_saved(reason: &str) -> String {
    format!("Could not save the settings of openatk: {reason}")
}

/// Why the tray icon could not be shown.
#[must_use]
pub fn tray_icon_failed(reason: &str) -> String {
    format!("Could not show the tray icon: {reason}")
}

/// Why keys cannot be captured.
#[must_use]
pub fn key_capture_failed(reason: &str) -> String {
    format!("Could not listen for a key: {reason}")
}

/// Why keys cannot be captured: the system gives the keyboard to one app at a time.
#[cfg(target_os = "linux")]
pub const KEYBOARD_IN_USE: &str = "another app holds the keyboard";
/// Why keys cannot be captured: what the user types goes elsewhere.
#[cfg(target_os = "linux")]
pub const WINDOW_NOT_IN_FRONT: &str = "the window is not in front";

/// A lift-off height.
#[must_use]
pub fn lift_off_height(tenths: u8) -> String {
    format!("{}.{} mm", tenths / 10, tenths % 10)
}

/// A debounce time.
#[must_use]
pub fn milliseconds(milliseconds: u8) -> String {
    format!("{milliseconds} ms")
}

/// A sleep time: whole minutes as minutes, anything else as seconds.
#[must_use]
pub fn sleep_time(seconds: u16) -> String {
    if seconds > 0 && seconds.is_multiple_of(60) {
        format!("{} min", seconds / 60)
    } else {
        format!("{seconds} s")
    }
}

/// The battery on its own.
#[must_use]
pub fn battery(display: BatteryDisplay) -> String {
    match display {
        BatteryDisplay::Charging => CHARGING.to_owned(),
        BatteryDisplay::Percent(percent) => format!("{percent}%"),
    }
}

/// The battery line of the menu.
#[must_use]
pub fn battery_line(display: BatteryDisplay) -> String {
    format!("Battery: {}", battery(display))
}

/// The number of the profile at `index`. The byte comes from the mouse unchecked, so it is widened
/// before adding.
fn profile_number(index: u8) -> u16 {
    u16::from(index) + 1
}

/// The profile at `index`, counted from 0 and shown from 1.
#[must_use]
pub fn profile(index: u8) -> String {
    format!("Profile {}", profile_number(index))
}

/// The title of the profile submenu.
#[must_use]
pub fn profile_title(index: u8) -> String {
    format!("Profile: {}", profile_number(index))
}

/// A polling rate.
#[must_use]
pub fn hertz(hertz: u32) -> String {
    format!("{hertz} Hz")
}

/// The title of the polling submenu.
#[must_use]
pub fn polling_title(hz: u32) -> String {
    format!("Polling: {}", hertz(hz))
}

/// The stage at `index`, counted from 0 and shown from 1.
#[must_use]
pub fn stage(index: usize) -> String {
    format!("Stage {}", index + 1)
}

/// The title of the DPI submenu, or a dash when the current stage is not among the stages.
#[must_use]
pub fn dpi_title(stage: Option<&DpiStage>) -> String {
    let value = stage.map_or_else(|| NO_VALUE.to_owned(), stage_value);

    format!("DPI: {value}")
}

/// A stage as a menu item.
#[must_use]
pub fn dpi(stage: &DpiStage) -> String {
    format!("{} DPI", stage_value(stage))
}

/// A stage's value: one number, or X / Y when the axes differ.
fn stage_value(stage: &DpiStage) -> String {
    if stage.x == stage.y {
        stage.x.to_string()
    } else {
        format!("{} / {}", stage.x, stage.y)
    }
}

/// A stage whose axes differ.
#[must_use]
pub fn split_dpi(stage: &DpiStage) -> String {
    format!("X {}, Y {}", stage.x, stage.y)
}

/// A button of the mouse.
#[must_use]
pub fn button(button: Button) -> &'static str {
    match button {
        Button::Left => "Left button",
        Button::Right => "Right button",
        Button::Middle => "Wheel button",
        Button::Side1 => "Side button 1",
        Button::Side2 => "Side button 2",
    }
}

/// An action of a button.
#[must_use]
pub fn action(action: ButtonAction) -> String {
    let name = match action {
        ButtonAction::Mouse(MouseAction::Disabled) => "Disabled",
        ButtonAction::Mouse(MouseAction::Left) => "Left click",
        ButtonAction::Mouse(MouseAction::Right) => "Right click",
        ButtonAction::Mouse(MouseAction::Middle) => "Middle click",
        ButtonAction::Mouse(MouseAction::Side1) => "Back",
        ButtonAction::Mouse(MouseAction::Side2) => "Forward",
        ButtonAction::Dpi(DpiAction::Cycle) => "DPI cycle",
        ButtonAction::Dpi(DpiAction::Plus) => "DPI up",
        ButtonAction::Dpi(DpiAction::Minus) => "DPI down",
        ButtonAction::Wheel(WheelAction::Up) => "Scroll up",
        ButtonAction::Wheel(WheelAction::Down) => "Scroll down",
        ButtonAction::Profile(ProfileAction::Profile(index)) => return profile(index),
        ButtonAction::Profile(ProfileAction::Cycle) => "Cycle profile",
        ButtonAction::Shortcut => "Keyboard key",
        ButtonAction::Other { class, .. } => return format!("Other (class {class})"),
    };

    name.to_owned()
}
