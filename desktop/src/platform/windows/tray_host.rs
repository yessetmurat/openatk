//! Whether the desktop has a tray.

/// Returns whether the desktop has a tray now, and calls `on_change` with the new answer whenever
/// that changes. Windows always has one.
#[must_use]
pub fn watch_tray_host(_on_change: impl Fn(bool) + Send + 'static) -> bool {
    true
}
