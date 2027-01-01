//! A message bus of its own for each test, apart from the user's session.

use std::fs;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};

use tempfile::TempDir;
use zbus::Address;

/// Everyone on this bus may own every name and call everyone. It starts no services. The daemon
/// wants an address here, but listens at the one of its command line.
const CONFIG: &str = r#"<!DOCTYPE busconfig PUBLIC
 "-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN"
 "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig>
  <type>session</type>
  <listen>unix:tmpdir=/tmp</listen>
  <policy context="default">
    <allow send_destination="*" eavesdrop="true"/>
    <allow eavesdrop="true"/>
    <allow own="*"/>
  </policy>
</busconfig>
"#;

/// A running bus; it stops when this is dropped.
pub(super) struct TestBus {
    daemon: Child,
    address: Address,
    _folder: TempDir,
}

impl TestBus {
    /// Starts a bus, which is ready for connections when this returns.
    ///
    /// # Panics
    /// When the system has no `dbus-daemon`, which the tests need.
    pub(super) fn start() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let config = folder.path().join("bus.conf");
        fs::write(&config, CONFIG).unwrap();

        let mut daemon = Command::new("dbus-daemon")
            .arg("--nofork")
            .arg("--print-address")
            .arg(format!("--config-file={}", config.display()))
            .arg(format!("--address=unix:dir={}", folder.path().display()))
            .stdout(Stdio::piped())
            .spawn()
            .expect("these tests need the program dbus-daemon; install it");

        // The daemon prints its address once it listens, or ends without one.
        let mut address = String::new();
        let output = daemon.stdout.take().expect("the output is piped");
        BufReader::new(output).read_line(&mut address).unwrap();

        Self {
            daemon,
            address: address.trim().try_into().expect("dbus-daemon has started"),
            _folder: folder,
        }
    }

    /// Returns where the bus listens.
    pub(super) fn address(&self) -> Address {
        self.address.clone()
    }
}

impl Drop for TestBus {
    fn drop(&mut self) {
        // This fails only when the daemon has ended by itself.
        let _ = self.daemon.kill();
        let _ = self.daemon.wait();
    }
}
