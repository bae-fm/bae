//! Serving the library's storage from this computer, and announcing the
//! computer on the local network: one task that brings both in line with the
//! person's choices, the networks the computer is on and the library's name
//! for it, each time one of them changes.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use bae_diagnostics::Diagnostics;
use bae_local_discovery::{Announcement, KeyHash};
use bae_networks::{
    ChosenNetwork, FirewallReader, NetworkAddress, NetworkError, NetworkLister, NoReach,
};
use bae_store::Store;
use bae_sync_status::{KeepingHere, RelaySwitch, SyncStatus};
use bae_util::error_text::CauseChain;
use tracing::{debug, info, warn};

use crate::local_network::LocalNetwork;
use crate::preferences::{ServingPreferences, ServingPreferencesError};

/// Whether the library's other devices can connect to this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServingStatus {
    /// Serving, at these addresses.
    Running {
        /// The ones on this computer's own networks: never none.
        addresses: Vec<ServedAddress>,
        /// The one from away, with its port, where the person set one.
        external: Option<String>,
        /// What the system's firewall keeps from it: none when it lets devices
        /// in on each network, and when bae can't tell.
        firewall: Option<FirewallBlock>,
    },
    NotRunning(NotRunning),
}

/// The networks on which the system's firewall lets no device connect to bae,
/// which goes on serving.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FirewallBlock {
    /// Each network that bae serves on.
    EveryNetwork,
    /// These, by the BSD names of their interfaces, and not the others.
    SomeNetworks { interfaces: Vec<String> },
}

impl ServingStatus {
    /// Whether no device can connect to this computer.
    fn is_unreachable(&self) -> bool {
        match self {
            Self::Running { firewall, .. } => *firewall == Some(FirewallBlock::EveryNetwork),
            Self::NotRunning(_) => true,
        }
    }
}

/// An address a device on the same network connects to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServedAddress {
    /// The address with its port: `192.168.1.20:4610`.
    pub address: String,
    /// The BSD name of the interface it is on.
    pub interface: String,
}

/// Why no device can connect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotRunning {
    /// Another program has the port. bae tries it again until it is free.
    PortTaken,
    /// The network chosen has no address: it is not connected.
    NetworkGone { interface: String },
    /// Every network is chosen and the computer is on none.
    NoNetwork,
    /// Anything else, with what was said of it.
    Failed { detail: String },
}

/// Whether devices on the local network can find this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Discovery {
    Announced,
    /// Nothing can be announced where bae serves, such as over a VPN, or bae
    /// doesn't serve.
    Nowhere,
    /// macOS doesn't let bae use the local network: the person refused, or
    /// hasn't answered yet.
    NotAllowed,
    Failed {
        detail: String,
    },
}

/// What the server is told to be in line with.
pub(crate) struct Wanted<'a> {
    pub(crate) here: &'a KeepingHere,
    pub(crate) preferences: &'a Result<ServingPreferences, ServingPreferencesError>,
    pub(crate) networks: &'a Result<Vec<NetworkAddress>, NetworkError>,
}

/// The library's server and its announcement.
pub(crate) struct Server {
    store: Store,
    sync_status: SyncStatus,
    networks: Arc<NetworkLister>,
    /// None on a system whose firewall bae doesn't read.
    firewall: Option<Arc<FirewallReader>>,
    local_network: LocalNetwork,
    /// Whether the library's builder has a relay, which coven refuses to serve
    /// through otherwise.
    has_relay: bool,
    diagnostics: Diagnostics,
    /// What coven was last told to serve, while it serves that.
    served: Option<Served>,
    announced: Option<Announced>,
    discovery: Discovery,
    /// Why the last try to serve failed. A taken port is tried each second, and
    /// the log has each reason once.
    not_running: Option<NotRunning>,
    /// Whether the server last found that no device can connect.
    unreachable: bool,
    /// Whether the sync status says that no device can connect.
    recorded_unreachable: bool,
    /// What the sync status was last told of the relay's switch.
    relay: Option<RelaySwitch>,
}

/// What coven serves, with the networks it serves on.
struct Served {
    options: coven::ServingOptions,
    networks: Vec<NetworkAddress>,
}

/// An announcement, with what it was made for.
struct Announced {
    key: KeyHash,
    port: u16,
    chosen: ChosenNetwork,
    announcement: Announcement,
}

impl Server {
    pub(crate) fn new(
        store: Store,
        sync_status: SyncStatus,
        networks: Arc<NetworkLister>,
        firewall: Option<Arc<FirewallReader>>,
        local_network: LocalNetwork,
        has_relay: bool,
        diagnostics: Diagnostics,
    ) -> Self {
        Self {
            store,
            sync_status,
            networks,
            firewall,
            local_network,
            has_relay,
            diagnostics,
            served: None,
            announced: None,
            discovery: Discovery::Nowhere,
            not_running: None,
            unreachable: false,
            recorded_unreachable: false,
            relay: None,
        }
    }

    /// Bring the server and the announcement in line with `wanted`, and say how
    /// both stand.
    pub(crate) async fn bring_in_line(&mut self, wanted: Wanted<'_>) -> (ServingStatus, Discovery) {
        // Ones that bae can't read turn the relay off, as the page shows them.
        let on = wanted.preferences.as_ref().is_ok_and(|preferences| preferences.relay);
        let switch = if on { RelaySwitch::On } else { RelaySwitch::Off };
        self.tell_relay(self.has_relay.then_some(switch)).await;
        let mut status = match self.serve(&wanted).await {
            Ok(status) => {
                self.not_running = None;
                status
            }
            Err(not_running) => {
                if self.not_running.as_ref() != Some(&not_running) {
                    warn!("this computer does not serve the library: {not_running:?}");
                    self.not_running = Some(not_running.clone());
                }
                self.stop_serving().await;
                ServingStatus::NotRunning(not_running)
            }
        };
        match (&status, &self.served, wanted.preferences) {
            (ServingStatus::Running { .. }, Some(served), Ok(preferences)) => {
                let port = served.options.listen.port();
                self.announce(wanted.here.key, port, preferences.network.chosen()).await;
            }
            _ => self.withdraw().await,
        }
        self.read_firewall(&mut status).await;
        (status, self.discovery.clone())
    }

    /// Read what the firewall keeps from the server that stands as `status`
    /// says, and say in `status` and in the sync status how that leaves it. The
    /// server and the announcement stay as they are.
    pub(crate) async fn read_firewall(&mut self, status: &mut ServingStatus) {
        if let (ServingStatus::Running { firewall, .. }, Some(served)) =
            (&mut *status, &self.served)
        {
            *firewall = self.blocked(served).await;
        }
        self.tell_unreachable(status.is_unreachable()).await;
    }

    /// Which of the networks of `served` the firewall lets no device in on.
    /// None when it can't be read: bae then says that it serves.
    async fn blocked(&self, served: &Served) -> Option<FirewallBlock> {
        let read = self.firewall.clone()?;
        let firewall = match self.diagnostics.blocking("read the firewall", move || read()).await {
            Ok(Ok(firewall)) => firewall,
            Ok(Err(error)) => {
                warn!("whether the firewall lets devices in is unknown: {}", CauseChain(&error));
                return None;
            }
            Err(failed) => {
                warn!("whether the firewall lets devices in is unknown: {failed}");
                return None;
            }
        };
        let mut interfaces: Vec<String> = Vec::new();
        let mut lets_in = false;
        for network in &served.networks {
            if firewall.lets_in(network, served.options.listen.port()) {
                lets_in = true;
            } else if !interfaces.contains(&network.interface) {
                interfaces.push(network.interface.clone());
            }
        }
        match (lets_in, interfaces.is_empty()) {
            (_, true) => None,
            (true, false) => Some(FirewallBlock::SomeNetworks { interfaces }),
            (false, false) => Some(FirewallBlock::EveryNetwork),
        }
    }

    /// Serve as `wanted` says, or say why no device can connect.
    async fn serve(&mut self, wanted: &Wanted<'_>) -> Result<ServingStatus, NotRunning> {
        let failed =
            |error: &dyn std::fmt::Display| NotRunning::Failed { detail: error.to_string() };
        let preferences = wanted.preferences.as_ref().map_err(|error| failed(error))?;
        let reach = preferences.network.chosen().reach(wanted.networks.as_ref()).map_err(
            |none| match none {
                NoReach::NotConnected { interface } => NotRunning::NetworkGone { interface },
                NoReach::Unread(error) => failed(error),
            },
        )?;
        let mut local = reach.network_addresses().to_vec();
        if local.is_empty() {
            return Err(NotRunning::NoNetwork);
        }
        // Devices try the addresses in this order, and few are on the other end
        // of a VPN.
        local.sort_by_key(|network| network.point_to_point);
        let options = coven::ServingOptions {
            listen: SocketAddr::new(reach.bind_address().into(), preferences.port),
            local: local
                .iter()
                .map(|network| coven::ServingAddress::from(IpAddr::V4(network.address)))
                .collect(),
            external: preferences.external.clone(),
            name: wanted.here.name.clone(),
            relay: self.has_relay && preferences.relay,
        };
        let serving = match (self.store.serving(), &self.served) {
            (Some(serving), Some(served)) if served.options == options => serving,
            _ => {
                self.served = None;
                self.store.start_serving(options.clone()).await.map_err(|error| match error {
                    coven::ServingError::NotServing(coven::NotServing::PortInUse) => {
                        NotRunning::PortTaken
                    }
                    error => failed(&CauseChain(&error)),
                })?
            }
        };
        let port = serving.listening.port();
        self.served = Some(Served { options, networks: local.clone() });
        Ok(ServingStatus::Running {
            addresses: local.into_iter().map(|network| served_address(network, port)).collect(),
            external: serving.addresses.external().map(ToString::to_string),
            firewall: None,
        })
    }

    async fn stop_serving(&mut self) {
        self.served = None;
        match self.store.stop_serving().await {
            Ok(()) => {}
            Err(error) => warn!("the library's server did not stop: {}", CauseChain(&error)),
        }
    }

    /// Announce the computer with `key` at `port` on `chosen`, or read again
    /// where that is when it is announced already. Serving goes on without an
    /// announcement: a device that knows an address connects to it.
    async fn announce(&mut self, key: coven::ComputerKey, port: u16, chosen: ChosenNetwork) {
        let Some(transport) = self.local_network.transport() else {
            self.discovery = Discovery::Nowhere;
            return;
        };
        let mdns_port = transport.port;
        let key = KeyHash::of(key.as_bytes());
        let current = self.announced.as_ref().is_some_and(|announced| {
            announced.key == key && announced.port == port && announced.chosen == chosen
        });
        if !current {
            self.withdraw().await;
        }
        let announced = match &mut self.announced {
            Some(announced) => announced.announcement.networks_changed().await,
            None => {
                let (networks, chosen_now) = (self.networks.clone(), chosen.clone());
                let started =
                    Announcement::start(key.clone(), port, chosen_now, networks, mdns_port).await;
                started.map(|announcement| {
                    self.announced = Some(Announced { key, port, chosen, announcement });
                })
            }
        };
        self.discovery = match announced {
            Ok(()) => match self.announced.as_ref().is_some_and(|now| now.announcement.announces())
            {
                true => Discovery::Announced,
                false => Discovery::Nowhere,
            },
            Err(error) => not_announced(&error),
        };
    }

    /// Take the announcement back, and wait until the network has heard.
    async fn withdraw(&mut self) {
        if let Some(announced) = self.announced.take() {
            announced.announcement.stop().await;
        }
        self.discovery = Discovery::Nowhere;
    }

    /// Wait until the announcement ends by itself, and say how that leaves it.
    /// It starts again the next time the server is brought in line.
    pub(crate) async fn announcement_ended(&mut self) -> Discovery {
        let Some(announced) = &mut self.announced else {
            return std::future::pending().await;
        };
        let ended = announced.announcement.ended().await;
        self.discovery = not_announced(&ended);
        self.discovery.clone()
    }

    /// Say in the sync status whether no device can connect. After a write that
    /// fails the sync status still says otherwise, so the server's task asks
    /// again until [`Self::sync_status_agrees`].
    pub(crate) async fn tell_unreachable(&mut self, unreachable: bool) {
        let failed_before = !self.sync_status_agrees();
        self.unreachable = unreachable;
        if self.sync_status_agrees() {
            return;
        }
        match self.sync_status.record_unreachable(unreachable).await {
            Ok(()) => self.recorded_unreachable = unreachable,
            Err(error) if failed_before => {
                debug!("whether devices can connect is still not recorded: {error}");
            }
            Err(error) => {
                self.diagnostics.report_failure("say whether devices can connect", &error)
            }
        }
    }

    /// Whether the sync status says what the server last found of whether
    /// devices can connect.
    pub(crate) fn sync_status_agrees(&self) -> bool {
        self.recorded_unreachable == self.unreachable
    }

    async fn tell_relay(&mut self, relay: Option<RelaySwitch>) {
        if self.relay == relay {
            return;
        }
        match self.sync_status.record_relay(relay).await {
            Ok(()) => self.relay = relay,
            // Told again the next time the server is brought in line.
            Err(error) => {
                self.diagnostics.report_failure("say whether the relay is turned on", &error)
            }
        }
    }

    /// Stop serving and announcing: the library is elsewhere, or closes.
    pub(crate) async fn stop(&mut self) {
        // The announcement first, so that no device finds a server that stops.
        self.withdraw().await;
        if self.served.is_some() {
            self.stop_serving().await;
        }
        self.tell_unreachable(false).await;
        self.tell_relay(None).await;
    }
}

fn served_address(network: NetworkAddress, port: u16) -> ServedAddress {
    ServedAddress {
        address: SocketAddr::new(IpAddr::V4(network.address), port).to_string(),
        interface: network.interface,
    }
}

fn not_announced(error: &bae_local_discovery::AnnounceError) -> Discovery {
    if matches!(error, bae_local_discovery::AnnounceError::Transport(error) if error.is_not_allowed())
    {
        info!("this computer is not announced: {error}");
        Discovery::NotAllowed
    } else {
        warn!("this computer is not announced: {error}");
        debug!("devices that know an address still connect");
        Discovery::Failed { detail: CauseChain(error).to_string() }
    }
}
