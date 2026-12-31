//! The networks this machine is on, read from the system, and notice of their
//! addresses changing.

use std::net::Ipv4Addr;

use bae_diagnostics::{error_kind, ErrorFields, TypedError};
#[cfg(desktop)]
use tokio_stream::StreamExt;

/// One IPv4 address the machine has on a network interface, which another
/// device can reach it at.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct NetworkAddress {
    /// The interface's BSD name, such as `en0`.
    pub interface: String,
    pub address: Ipv4Addr,
    /// Whether the interface is a link to one other end, as a VPN's is.
    /// Nothing is found by multicast there.
    pub point_to_point: bool,
}

/// Why the machine's addresses could not be read or watched.
#[derive(Debug, thiserror::Error)]
pub enum NetworkError {
    #[error("couldn't read this machine's network addresses: {0}")]
    Read(#[source] std::io::Error),
    #[cfg(desktop)]
    #[error("couldn't watch this machine's network addresses: {0}")]
    StartWatch(#[source] std::io::Error),
    #[cfg(desktop)]
    #[error("watching this machine's network addresses failed: {0}")]
    Watch(#[source] std::io::Error),
    #[cfg(desktop)]
    #[error("watching this machine's network addresses ended")]
    WatchEnded,
}

impl TypedError for NetworkError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            NetworkError {
                Read,
                #[cfg(desktop)]
                StartWatch,
                #[cfg(desktop)]
                Watch,
                #[cfg(desktop)]
                WatchEnded,
            }
        ));
        match self {
            Self::Read(error) => error.record(fields),
            #[cfg(desktop)]
            Self::StartWatch(error) | Self::Watch(error) => error.record(fields),
            #[cfg(desktop)]
            Self::WatchEnded => {}
        }
    }
}

/// Reads the machine's addresses now.
pub type NetworkLister = dyn Fn() -> Result<Vec<NetworkAddress>, NetworkError> + Send + Sync;

/// The addresses another device could reach this machine at, by interface name
/// and address: every IPv4 address except the loopback one and the link-local
/// ones a network interface gives itself when it found no network.
pub fn machine_addresses() -> Result<Vec<NetworkAddress>, NetworkError> {
    let mut addresses: Vec<NetworkAddress> = if_addrs::get_if_addrs()
        .map_err(NetworkError::Read)?
        .into_iter()
        .filter_map(|interface| match &interface.addr {
            if_addrs::IfAddr::V4(v4)
                if !interface.is_loopback()
                    && !v4.ip.is_link_local()
                    && !v4.ip.is_unspecified() =>
            {
                Some(NetworkAddress {
                    address: v4.ip,
                    point_to_point: interface.is_p2p(),
                    interface: interface.name,
                })
            }
            _ => None,
        })
        .collect();
    addresses.sort();
    Ok(addresses)
}

/// Notice that an address came, changed or went on some interface. It reports
/// that something changed, not what: the addresses are read again with
/// [`machine_addresses`].
#[cfg(desktop)]
pub struct AddressChanges(if_watch::tokio::IfWatcher);

#[cfg(desktop)]
impl AddressChanges {
    /// Start watching. Must run inside a tokio runtime.
    pub fn start() -> Result<Self, NetworkError> {
        if_watch::tokio::IfWatcher::new().map(Self).map_err(NetworkError::StartWatch)
    }

    /// Wait until an address changes.
    pub async fn changed(&mut self) -> Result<(), NetworkError> {
        match self.0.next().await {
            Some(Ok(_)) => Ok(()),
            Some(Err(error)) => Err(NetworkError::Watch(error)),
            None => Err(NetworkError::WatchEnded),
        }
    }
}
