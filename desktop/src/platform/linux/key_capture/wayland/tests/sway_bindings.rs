//! Tells which key bindings of Sway run.

use std::env;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;

use serde_json::Value;

const MAGIC: &[u8] = b"i3-ipc";
const SUBSCRIBE: u32 = 2;

/// A connection to the running Sway that hears of every binding it runs.
pub(super) struct SwayBindings(UnixStream);

impl SwayBindings {
    /// Starts to listen.
    pub(super) fn watch() -> Self {
        let path = env::var_os("SWAYSOCK").expect("the tests run in Sway");
        let events = br#"["binding"]"#;
        let mut socket = UnixStream::connect(path).unwrap();
        let length = u32::try_from(events.len()).unwrap();

        socket.write_all(MAGIC).unwrap();
        socket.write_all(&length.to_ne_bytes()).unwrap();
        socket.write_all(&SUBSCRIBE.to_ne_bytes()).unwrap();
        socket.write_all(events).unwrap();

        let mut bindings = Self(socket);
        assert_eq!(bindings.read()["success"], true);

        bindings
    }

    /// Waits for the next binding that runs, and returns its command.
    pub(super) fn next(&mut self) -> String {
        let event = self.read();

        event["binding"]["command"].as_str().unwrap().to_owned()
    }

    fn read(&mut self) -> Value {
        let mut header = [0; 14];
        self.0.read_exact(&mut header).unwrap();
        let length = u32::from_ne_bytes(header[6..10].try_into().unwrap());

        let mut body = vec![0; usize::try_from(length).unwrap()];
        self.0.read_exact(&mut body).unwrap();

        serde_json::from_slice(&body).unwrap()
    }
}
