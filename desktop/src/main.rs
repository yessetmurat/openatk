//! openatk for the desktop: the settings of the ATK F1 EXTREME mouse, in a window and in the tray.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod design_system;
mod model;
mod platform;
mod screens;

fn main() {
    app::run();
}
