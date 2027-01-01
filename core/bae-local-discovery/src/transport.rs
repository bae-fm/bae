//! What a browse or an announcement is made over, and why it could not be.

#[cfg(not(system_bonjour))]
use std::net::Ipv4Addr;

/// The UDP port mDNS is spoken on. Everything on the network speaks it on
/// [`MdnsPort::STANDARD`]; a test speaks it on a port of its own.
#[cfg(not(system_bonjour))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MdnsPort(pub u16);

#[cfg(not(system_bonjour))]
impl MdnsPort {
    pub const STANDARD: Self = Self(mdns_sd::MDNS_PORT);
}

/// The network interfaces mDNS is spoken on.
#[cfg(not(system_bonjour))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Interfaces {
    /// Each interface the machine has, as they come and go.
    Every,
    /// The interfaces with these addresses.
    At(Vec<Ipv4Addr>),
}

/// What a browse is made over. The system's Bonjour service chooses its port
/// and interfaces itself, so there it says nothing.
#[derive(Debug, Clone)]
pub struct Transport {
    #[cfg(not(system_bonjour))]
    pub port: MdnsPort,
    #[cfg(not(system_bonjour))]
    pub interfaces: Interfaces,
}

impl Transport {
    /// The networks this device is on.
    pub fn local_network() -> Self {
        Self {
            #[cfg(not(system_bonjour))]
            port: MdnsPort::STANDARD,
            #[cfg(not(system_bonjour))]
            interfaces: Interfaces::Every,
        }
    }
}

#[cfg(desktop)]
impl TransportError {
    /// Why no send got out, when each failed with one of `refused`: none when
    /// there was nothing to send. macOS gives a program without the permission
    /// "no route to host". One such refusal decides, whatever the others are,
    /// since the person can do something about that one.
    pub(crate) fn unsent(mut refused: Vec<std::io::Error>) -> Option<Self> {
        let not_allowed = |error: &std::io::Error| {
            cfg!(target_os = "macos") && error.kind() == std::io::ErrorKind::HostUnreachable
        };
        match refused.iter().position(not_allowed) {
            Some(at) => Some(Self::NotAllowed(refused.swap_remove(at))),
            None => refused.pop().map(Self::Send),
        }
    }
}

impl TransportError {
    /// Whether the system doesn't let bae use the local network, as far as it
    /// says ([`TransportError::NotAllowed`]).
    pub fn is_not_allowed(&self) -> bool {
        #[cfg(any(desktop, system_bonjour))]
        {
            matches!(self, Self::NotAllowed(_))
        }
        #[cfg(not(any(desktop, system_bonjour)))]
        {
            false
        }
    }
}

/// Why the local network could not be browsed or announced on.
#[derive(Debug, thiserror::Error)]
pub enum TransportError {
    #[cfg(not(system_bonjour))]
    #[error("couldn't open UDP port {port}: {error}")]
    Port {
        port: u16,
        #[source]
        error: std::io::Error,
    },
    /// No interface let the socket join the multicast group.
    #[cfg(not(system_bonjour))]
    #[error("couldn't join the mDNS group on any network: {0}")]
    Group(#[source] std::io::Error),
    /// The system doesn't let bae use the local network: the person refused,
    /// or on macOS hasn't answered yet. The system tells nobody when they allow
    /// it, so the caller starts again, such as when they come back to the app.
    #[cfg(any(desktop, system_bonjour))]
    #[error("the system doesn't let bae use the local network: {0}")]
    NotAllowed(#[source] std::io::Error),
    /// Each send failed for another reason.
    #[cfg(desktop)]
    #[error("couldn't send to the network: {0}")]
    Send(#[source] std::io::Error),
    #[cfg(not(system_bonjour))]
    #[error(transparent)]
    Networks(#[from] bae_networks::NetworkError),
    #[cfg(not(system_bonjour))]
    #[error("mDNS failed: {0}")]
    Mdns(#[from] mdns_sd::Error),
    /// The system's Bonjour service refused, with its error code.
    #[cfg(system_bonjour)]
    #[error("the system's Bonjour service failed: error {0}")]
    Bonjour(i32),
    #[cfg(system_bonjour)]
    #[error("couldn't open the pipe that stops the browse: {0}")]
    StopPipe(#[source] std::io::Error),
    #[error("couldn't start the thread that reads the browse: {0}")]
    Thread(#[source] std::io::Error),
}
