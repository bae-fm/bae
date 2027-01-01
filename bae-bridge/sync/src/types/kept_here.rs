//! How this computer serves a library that it keeps, and the person's choices
//! for it.

use bae_bridge_shared::BridgeNetworkChoice;

/// The networks devices connect on.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeServedNetwork {
    /// Every network the computer is on.
    Every,
    /// One network, by its interface's BSD name, such as `en0`.
    Interface { interface: String },
}

mirror_enum! {
    BridgeServedNetwork = bae_own_computer::ServedNetwork,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    variants: { Every, Interface(interface) },
}

/// What came of an address typed as the computer's external one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeExternalAddressOutcome {
    Saved,
    /// The text is no address, and nothing was saved.
    NotAnAddress,
}

/// Whether this computer keeps the library, and how.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeKeptLibrary {
    /// It doesn't: the library is in the cloud, on another computer or only on
    /// this one.
    Elsewhere,
    Here {
        kept: BridgeKeptHere,
    },
    /// bae could not find out, with what was said of it. It serves no device
    /// until it can.
    Unknown {
        detail: String,
    },
}

/// The library as the computer that keeps it serves it.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeKeptHere {
    /// The networks the person chose to have devices connect on.
    pub network: BridgeServedNetwork,
    /// The port bae listens on.
    pub port: u16,
    /// The address for devices away from home, as the person's field shows it.
    pub external: Option<String>,
    /// The networks to choose from; none when bae could not read this
    /// computer's networks, which `serving` then says.
    pub networks: Option<Vec<BridgeNetworkChoice>>,
    pub serving: BridgeServing,
    pub discovery: BridgeDiscovery,
}

/// Whether the library's other devices can connect to this computer.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeServing {
    /// bae listens for them on this computer's networks.
    Running {
        /// The addresses that they can connect at: none at which the system's
        /// firewall blocks bae.
        addresses: Vec<BridgeConnectAddress>,
        /// What the system's firewall keeps from bae; none on macOS and Linux,
        /// whose firewalls bae doesn't read.
        firewall: Option<BridgeFirewallBlock>,
    },
    NotRunning {
        reason: BridgeNotServing,
    },
}

/// The networks on which the system's firewall lets no device connect. Mirrors
/// `bae_own_computer::FirewallBlock`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeFirewallBlock {
    /// Each network that bae listens on, so no device can connect.
    EveryNetwork,
    /// These, by the BSD names of their interfaces, and not the others.
    SomeNetworks { interfaces: Vec<String> },
}

/// An address that a device on the same network connects to.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeConnectAddress {
    /// The address with its port.
    pub address: String,
    /// The BSD name of the interface it is on.
    pub interface: String,
}

/// Why no device can connect. Mirrors `bae_own_computer::NotRunning`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeNotServing {
    /// Another app has the port. bae tries it again until it is free.
    PortTaken,
    /// The network chosen is not connected.
    NetworkGone { interface: String },
    /// Every network is chosen and the computer is on none.
    NoNetwork,
    /// Anything else, with what was said of it.
    Failed { detail: String },
}

/// Whether devices on the local network can find this computer. Mirrors
/// `bae_own_computer::Discovery`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeDiscovery {
    Announced,
    /// Nothing is announced where bae serves, such as over a VPN, or bae
    /// doesn't serve.
    Nowhere,
    /// The system doesn't let bae use the local network.
    NotAllowed,
    Failed {
        detail: String,
    },
}

mirror_enum! {
    BridgeFirewallBlock = bae_own_computer::FirewallBlock,
    from_core: pub(crate) fn,
    variants: { EveryNetwork, SomeNetworks { interfaces } },
}

mirror_enum! {
    BridgeNotServing = bae_own_computer::NotRunning,
    from_core: pub(crate) fn,
    variants: { PortTaken, NetworkGone { interface }, NoNetwork, Failed { detail } },
}

mirror_enum! {
    BridgeDiscovery = bae_own_computer::Discovery,
    from_core: pub(crate) fn,
    variants: { Announced, Nowhere, NotAllowed, Failed { detail } },
}

impl BridgeConnectAddress {
    fn from_core(served: &bae_own_computer::ServedAddress) -> Self {
        let bae_own_computer::ServedAddress { address, interface, blocked: _ } = served;
        Self { address: address.clone(), interface: interface.clone() }
    }
}

impl BridgeServing {
    fn from_core(status: bae_own_computer::ServingStatus) -> Self {
        match status {
            // The external address is the person's own, which its row shows.
            bae_own_computer::ServingStatus::Running { .. } => Self::Running {
                addresses: status.open_addresses().map(BridgeConnectAddress::from_core).collect(),
                firewall: status.firewall_block().map(BridgeFirewallBlock::from_core),
            },
            bae_own_computer::ServingStatus::NotRunning(reason) => {
                Self::NotRunning { reason: BridgeNotServing::from_core(reason) }
            }
        }
    }
}

impl BridgeKeptHere {
    fn from_core(kept: bae_own_computer::KeptHere) -> Self {
        let bae_own_computer::KeptHere { preferences, networks, status, discovery } = kept;
        // The relay's switch is no fact of the page: a build with no relay has
        // none to show.
        let bae_own_computer::ServingPreferences { network, port, external, relay: _ } =
            preferences;
        Self {
            network: BridgeServedNetwork::from_core(network),
            port,
            external: external.map(|address| address.to_string()),
            networks: networks
                .map(|networks| networks.into_iter().map(BridgeNetworkChoice::from_core).collect()),
            serving: BridgeServing::from_core(status),
            discovery: BridgeDiscovery::from_core(discovery),
        }
    }
}

impl BridgeKeptLibrary {
    pub(crate) fn from_core(kept: bae_own_computer::KeptLibrary) -> Self {
        match kept {
            bae_own_computer::KeptLibrary::Elsewhere => Self::Elsewhere,
            bae_own_computer::KeptLibrary::Here(kept) => {
                Self::Here { kept: BridgeKeptHere::from_core(kept) }
            }
            bae_own_computer::KeptLibrary::Unknown { detail } => Self::Unknown { detail },
        }
    }
}
