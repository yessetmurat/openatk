//! One running copy of the app per session: it owns a name on the session bus, where a second
//! start finds it.

use std::collections::HashMap;
use std::mem;
use std::sync::{Mutex, PoisonError};

use zbus::blocking::Connection;
use zbus::blocking::connection::Builder;
use zbus::fdo::RequestNameFlags;
use zbus::zvariant::Value;
use zbus::{Address, interface};

/// Where the app's object is, by the rules for `org.freedesktop.Application`: the app's id with
/// slashes.
const OBJECT: &str = "/app/openatk";

/// The interface of a running app, by its D-Bus name.
const INTERFACE: &str = "org.freedesktop.Application";

/// What the desktop and a second start can ask of the running copy. The app opens no files and has
/// no actions of its own, so all of it asks for the window.
struct Application<F> {
    /// The bus needs a type that threads can share.
    on_open: Mutex<F>,
}

#[interface(name = "org.freedesktop.Application")]
impl<F: Fn() + Send + 'static> Application<F> {
    fn activate(&self, _platform_data: HashMap<&str, Value<'_>>) {
        self.ask_for_window();
    }

    fn open(&self, _uris: Vec<&str>, _platform_data: HashMap<&str, Value<'_>>) {
        self.ask_for_window();
    }

    fn activate_action(
        &self,
        _action_name: &str,
        _parameter: Vec<Value<'_>>,
        _platform_data: HashMap<&str, Value<'_>>,
    ) {
        self.ask_for_window();
    }
}

impl<F: Fn()> Application<F> {
    fn ask_for_window(&self) {
        let on_open = self.on_open.lock().unwrap_or_else(PoisonError::into_inner);

        on_open();
    }
}

/// Becomes the running copy named `name`, which calls `on_open` whenever a later start, or the
/// desktop, asks for its window. Returns `false` when another copy runs already; that copy is
/// asked for its window if `wants_window`. The app runs without the check when there is no session
/// bus, or when the other copy quits before it answers.
#[must_use]
pub fn claim_single_instance(
    name: &str,
    wants_window: bool,
    on_open: impl Fn() + Send + 'static,
) -> bool {
    claim_on(Address::session(), name, wants_window, on_open)
}

/// Does the work of [`claim_single_instance`] on `bus`.
fn claim_on(
    bus: zbus::Result<Address>,
    name: &str,
    wants_window: bool,
    on_open: impl Fn() + Send + 'static,
) -> bool {
    bus.and_then(|bus| try_claim(bus, name, wants_window, on_open))
        .unwrap_or(true)
}

/// Returns whether this is the first copy on `bus`.
fn try_claim(
    bus: Address,
    name: &str,
    wants_window: bool,
    on_open: impl Fn() + Send + 'static,
) -> zbus::Result<bool> {
    let application = Application {
        on_open: Mutex::new(on_open),
    };

    // The object is there before the name, so a start that finds the name finds the object.
    let connection = Builder::address(bus)?
        .serve_at(OBJECT, application)?
        .build()?;

    match connection.request_name_with_flags(name, RequestNameFlags::DoNotQueue.into()) {
        Ok(_) => {
            // The name belongs to the connection, which lasts as long as the program.
            mem::forget(connection);

            Ok(true)
        }
        Err(zbus::Error::NameTaken) => {
            if wants_window {
                ask_running_copy(&connection, name)?;
            }

            Ok(false)
        }
        Err(error) => Err(error),
    }
}

/// Asks the running copy for its window.
///
/// # Errors
/// The bus's error when that copy gives no answer, because it quits at this moment.
fn ask_running_copy(connection: &Connection, name: &str) -> zbus::Result<()> {
    let platform_data = HashMap::<&str, Value<'_>>::new();

    connection.call_method(
        Some(name),
        OBJECT,
        Some(INTERFACE),
        "Activate",
        &(platform_data,),
    )?;

    Ok(())
}

#[cfg(test)]
mod tests;
