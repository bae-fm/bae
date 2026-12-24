//! A D-Bus bus of a test's own, for the services that ask D-Bus.

use std::{
    io::{BufRead, BufReader},
    process::{Child, Command, Stdio},
};

/// A bus that no other program is on, stopped when dropped.
pub(crate) struct PrivateBus(Child);

impl PrivateBus {
    /// The bus and the address to connect to it at.
    pub(crate) fn start() -> (Self, String) {
        let mut bus = Self(
            Command::new("dbus-daemon")
                .args(["--session", "--nofork", "--print-address=1"])
                .stdout(Stdio::piped())
                .spawn()
                .expect("start the private bus"),
        );
        let mut address = String::new();
        BufReader::new(bus.0.stdout.take().unwrap()).read_line(&mut address).unwrap();
        assert!(!address.trim().is_empty(), "the private bus must report its address");
        (bus, address.trim().to_owned())
    }
}

impl Drop for PrivateBus {
    fn drop(&mut self) {
        if self.0.try_wait().expect("check the private bus").is_none() {
            self.0.kill().expect("stop the private bus");
            self.0.wait().expect("reap the private bus");
        }
    }
}
