use std::collections::HashMap;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::thread;

use zbus::blocking::connection::Builder;
use zbus::blocking::{Connection, MessageIterator, Proxy};
use zbus::zvariant::Value;

use super::*;
use crate::platform::linux::test_bus::TestBus;

const NAME: &str = "app.openatk";

/// Becomes the first copy on `bus` and returns the requests for its window.
fn first_copy_on(bus: &TestBus) -> Receiver<()> {
    let (sender, requests) = mpsc::channel();

    let is_first = claim_on(Ok(bus.address()), NAME, true, move || {
        sender.send(()).unwrap();
    });
    assert!(is_first);

    requests
}

/// A program on `bus` that is not a copy of the app.
fn client_of(bus: &TestBus) -> Connection {
    Builder::address(bus.address()).unwrap().build().unwrap()
}

// A request is answered only after the running copy has handled it, so none of the tests waits.

#[test]
fn a_second_start_asks_the_first_for_its_window() {
    let bus = TestBus::start();
    let requests = first_copy_on(&bus);
    assert!(requests.try_recv().is_err());

    let is_second_silent = claim_on(Ok(bus.address()), NAME, false, || {});
    assert!(!is_second_silent);
    assert!(requests.try_recv().is_err());

    let is_third = claim_on(Ok(bus.address()), NAME, true, || {});
    assert!(!is_third);
    assert_eq!(requests.try_iter().count(), 1);
}

#[test]
fn the_desktop_can_ask_for_the_window_in_three_ways() {
    let bus = TestBus::start();
    let requests = first_copy_on(&bus);
    let desktop = client_of(&bus);
    let application = Proxy::new(
        &desktop,
        NAME,
        "/app/openatk",
        "org.freedesktop.Application",
    )
    .unwrap();
    let no_data = HashMap::<&str, Value<'_>>::new();

    application.call_method("Activate", &(&no_data,)).unwrap();
    assert_eq!(requests.try_iter().count(), 1);

    let files = ["file:///tmp/file"].as_slice();
    application.call_method("Open", &(files, &no_data)).unwrap();
    assert_eq!(requests.try_iter().count(), 1);

    let parameters = vec![Value::from(1)];
    application
        .call_method("ActivateAction", &("action", parameters, &no_data))
        .unwrap();
    assert_eq!(requests.try_iter().count(), 1);
}

#[test]
fn a_start_that_meets_a_quitting_copy_runs_itself() {
    let bus = TestBus::start();
    let quitting = client_of(&bus);
    quitting.request_name(NAME).unwrap();
    let mut messages = MessageIterator::from(&quitting);

    let address = bus.address();
    let start = thread::spawn(move || claim_on(Ok(address), NAME, true, || {}));
    let request = messages.find(|message| {
        let message = message.as_ref().unwrap();
        message
            .header()
            .member()
            .is_some_and(|name| name == "Activate")
    });
    quitting.close().unwrap();

    assert!(request.is_some());
    assert!(start.join().unwrap());
}

#[test]
fn without_a_session_bus_the_app_runs() {
    let folder = tempfile::tempdir().unwrap();
    let nobody = format!("unix:path={}", folder.path().join("bus").display());

    assert!(claim_on(nobody.as_str().try_into(), NAME, true, || {}));
    assert!(claim_on("no address".try_into(), NAME, true, || {}));
}
