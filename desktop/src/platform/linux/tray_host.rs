//! Whether the desktop has a tray: a program on the session bus that collects tray icons, with a
//! panel that shows them.

use std::thread;

use zbus::Address;
use zbus::blocking::connection::Builder;
use zbus::blocking::fdo::DBusProxy;
use zbus::blocking::{MessageIterator, Proxy};
use zbus::message::Type;
use zbus::proxy::MethodFlags;
use zbus::zvariant::OwnedValue;

/// The program that collects the icons, by its D-Bus name, which is also that of its interface.
const WATCHER: &str = "org.kde.StatusNotifierWatcher";

/// Where the object of that program is.
const OBJECT: &str = "/StatusNotifierWatcher";

/// Tells whether a panel shows the icons: a property of the watcher.
const HAS_HOST: &str = "IsStatusNotifierHostRegistered";

/// The signals after which the answer can be another one: the watcher starts or ends, and a panel
/// comes or goes.
const SIGNALS: [&str; 3] = [
    "type='signal',sender='org.freedesktop.DBus',interface='org.freedesktop.DBus',\
     member='NameOwnerChanged',arg0='org.kde.StatusNotifierWatcher'",
    "type='signal',sender='org.kde.StatusNotifierWatcher',\
     interface='org.kde.StatusNotifierWatcher',member='StatusNotifierHostRegistered'",
    "type='signal',sender='org.kde.StatusNotifierWatcher',\
     interface='org.kde.StatusNotifierWatcher',member='StatusNotifierHostUnregistered'",
];

/// Returns whether the desktop has a tray now, and calls `on_change`, on another thread, with the
/// new answer whenever that changes. Without a session bus there is no tray.
#[must_use]
pub fn watch_tray_host(on_change: impl Fn(bool) + Send + 'static) -> bool {
    watch_on(Address::session(), on_change)
}

/// Does the work of [`watch_tray_host`] on `bus`.
fn watch_on(bus: zbus::Result<Address>, on_change: impl Fn(bool) + Send + 'static) -> bool {
    bus.and_then(|bus| try_watch(bus, on_change))
        .unwrap_or(false)
}

/// Returns whether there is a tray on `bus`, and keeps watching on a thread of its own, which lasts
/// as long as the connection.
fn try_watch(bus: Address, on_change: impl Fn(bool) + Send + 'static) -> zbus::Result<bool> {
    let connection = Builder::address(bus)?.build()?;
    let watcher = Proxy::new(
        &connection,
        WATCHER,
        OBJECT,
        "org.freedesktop.DBus.Properties",
    )?;

    // The signals are asked for before the first look, so no change falls between the two.
    let messages = MessageIterator::from(&connection);
    let bus = DBusProxy::new(&connection)?;
    for signal in SIGNALS {
        bus.add_match_rule(signal.try_into()?)?;
    }

    let has_tray = panel_shows_icons(&watcher);
    thread::spawn(move || report_changes(messages, &watcher, has_tray, on_change));

    Ok(has_tray)
}

/// Looks again after every signal, and after the end of the bus, and tells `on_change` when the
/// answer is no longer `has_tray`.
fn report_changes(
    messages: MessageIterator,
    watcher: &Proxy<'_>,
    mut has_tray: bool,
    on_change: impl Fn(bool),
) {
    for message in messages {
        // The answers to the looks come here too.
        if message.is_ok_and(|message| message.message_type() != Type::Signal) {
            continue;
        }

        let has_tray_now = panel_shows_icons(watcher);

        if has_tray_now != has_tray {
            has_tray = has_tray_now;
            on_change(has_tray);
        }
    }
}

/// Returns whether a panel shows icons now. The look starts no program.
fn panel_shows_icons(watcher: &Proxy<'_>) -> bool {
    let answer: zbus::Result<Option<OwnedValue>> =
        watcher.call_with_flags("Get", MethodFlags::NoAutoStart.into(), &(WATCHER, HAS_HOST));

    answer
        .ok()
        .flatten()
        .is_some_and(|answer| bool::try_from(answer).unwrap_or(false))
}

#[cfg(test)]
mod tests;
