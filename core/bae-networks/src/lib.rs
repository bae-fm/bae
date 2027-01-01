//! The networks this machine is on, and a person's choice of the ones a server
//! of bae's is reached on.
//!
//! [`ChosenNetwork`] is the choice as a person makes it and a setting keeps it.
//! [`machine_addresses`] reads the addresses the machine has now, and
//! [`ChosenNetwork::reach`] says which of them the choice gives. The names the
//! apps show for the networks are the apps' own, read from the system by each
//! interface's name. [`Firewall`] says whether the system's firewall lets devices
//! connect on those networks.

use std::net::Ipv4Addr;

use serde::{Deserialize, Serialize};

#[cfg(desktop)]
pub mod firewall;
mod machine;

#[cfg(desktop)]
pub use firewall::{machine_firewall, Firewall, FirewallReader};
#[cfg(desktop)]
pub use machine::AddressChanges;
pub use machine::{machine_addresses, NetworkAddress, NetworkError, NetworkLister};

/// Where a server listens: on this machine only, on one network by its
/// interface, or on every network. A network is kept as its interface (the BSD
/// name, such as `en0`), never as its address, so the server follows it to a
/// new address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChosenNetwork {
    ThisMachine,
    Interface(String),
    Every,
}

/// Which addresses reach a server on the network chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reach {
    /// This machine only.
    ThisMachine,
    /// One network, at the address it has.
    Network(NetworkAddress),
    /// Every network the machine is on, at each of their addresses.
    Every(Vec<NetworkAddress>),
}

/// Why the choice of network gives no address now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoReach<E> {
    /// The network chosen has no address: it is not connected.
    NotConnected { interface: String },
    /// The machine's addresses could not be read.
    Unread(E),
}

/// A network the person can choose to listen on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkChoice {
    /// The interface's BSD name.
    pub interface: String,
    /// Its address; none when it is the network chosen and has none now.
    pub address: Option<Ipv4Addr>,
}

impl ChosenNetwork {
    /// What reaches a server on this choice, given the machine's addresses as
    /// they were just read. This machine alone needs no address, so a failed
    /// read doesn't stand in its way.
    pub fn reach<E>(
        &self,
        listed: Result<impl AsRef<[NetworkAddress]>, E>,
    ) -> Result<Reach, NoReach<E>> {
        match (self, listed) {
            (Self::ThisMachine, _) => Ok(Reach::ThisMachine),
            (Self::Every | Self::Interface(_), Err(error)) => Err(NoReach::Unread(error)),
            (Self::Every, Ok(listed)) => Ok(Reach::Every(listed.as_ref().to_vec())),
            (Self::Interface(interface), Ok(listed)) => listed
                .as_ref()
                .iter()
                .find(|network| network.interface == *interface)
                .cloned()
                .map(Reach::Network)
                .ok_or_else(|| NoReach::NotConnected { interface: interface.clone() }),
        }
    }

    /// The networks to choose from while this is the choice: one per interface
    /// that has an address, and the interface chosen even when it has none.
    pub fn networks_to_choose(&self, listed: &[NetworkAddress]) -> Vec<NetworkChoice> {
        let mut choices: Vec<NetworkChoice> = Vec::new();
        for network in listed {
            if !choices.iter().any(|choice| choice.interface == network.interface) {
                choices.push(NetworkChoice {
                    interface: network.interface.clone(),
                    address: Some(network.address),
                });
            }
        }
        if let Self::Interface(interface) = self {
            if !choices.iter().any(|choice| choice.interface == *interface) {
                choices.push(NetworkChoice { interface: interface.clone(), address: None });
                choices.sort_by(|a, b| a.interface.cmp(&b.interface));
            }
        }
        choices
    }
}

impl Reach {
    /// The address a server with this reach binds.
    pub fn bind_address(&self) -> Ipv4Addr {
        match self {
            Self::ThisMachine => Ipv4Addr::LOCALHOST,
            Self::Network(network) => network.address,
            Self::Every(_) => Ipv4Addr::UNSPECIFIED,
        }
    }

    /// The addresses another device reaches the server at: none for this
    /// machine alone.
    pub fn network_addresses(&self) -> &[NetworkAddress] {
        match self {
            Self::ThisMachine => &[],
            Self::Network(network) => std::slice::from_ref(network),
            Self::Every(networks) => networks,
        }
    }
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
