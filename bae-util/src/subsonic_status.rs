//! What the Subsonic server is doing, as Settings shows it: off, running at
//! which addresses, or not running and why. The server's controller makes these
//! values and the composition root hands them to the apps, so they sit beside
//! the server lifecycle values of `server`.

use std::net::Ipv4Addr;

/// What the Subsonic server is doing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubsonicStatus {
    /// The person has it switched off.
    Off,
    /// Serving, at these addresses.
    Running { addresses: Vec<ServedAddress> },
    /// Switched on and not serving, for these reasons: never none.
    NotRunning { causes: Vec<NotRunning>, tone: NotRunningTone },
}

impl SubsonicStatus {
    /// Not running for `causes`, which are never none.
    pub fn not_running(causes: Vec<NotRunning>) -> Self {
        let tone = if causes.iter().any(|cause| matches!(cause, NotRunning::Failed { .. })) {
            NotRunningTone::Danger
        } else {
            NotRunningTone::Warning
        };
        Self::NotRunning { causes, tone }
    }
}

/// How much a server that is switched on and not running needs the person:
/// a warning when something they can set stands in the way, danger when the
/// server could not start for a reason of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotRunningTone {
    Warning,
    Danger,
}

/// An address a Subsonic app connects to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServedAddress {
    /// The server's address with its port, never `0.0.0.0` and without the
    /// path the API lives under: `http://192.168.1.20:4533`.
    pub url: String,
    /// The BSD name of the interface it is on; none for this machine itself.
    pub interface: Option<String>,
}

/// One reason the server is switched on and not serving.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotRunning {
    /// No username to sign in with.
    MissingUsername,
    /// No password to sign in with.
    MissingPassword,
    /// The port is not a number from 1 to 65535.
    PortOutOfRange,
    /// Another program holds the port.
    PortTaken,
    /// The network chosen has no address: it is not connected.
    NetworkGone { interface: String },
    /// Anything else: what the system said.
    Failed { detail: String },
}

/// A network the person can choose to listen on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkChoice {
    /// The interface's BSD name.
    pub interface: String,
    /// Its address; none when it is the network chosen and has none now.
    pub address: Option<Ipv4Addr>,
}

/// The Subsonic server as Settings shows it besides what the person set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubsonicView {
    pub status: SubsonicStatus,
    /// The networks to choose from, by interface name: those with an address,
    /// and the one chosen even when it has none.
    pub networks: Vec<NetworkChoice>,
    /// Whether a password is saved.
    pub password_saved: bool,
}
