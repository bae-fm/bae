//! Saying on the local network that a computer is there.

use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;

use bae_networks::{ChosenNetwork, NetworkError, NetworkLister, NoReach};
use mdns_sd::{DaemonEvent, Receiver, ServiceInfo};
use tracing::{debug, info, warn};

use crate::key_hash::{KeyHash, COMPUTER};
use crate::mdns::{check_sends, Daemon};
use crate::transport::{Interfaces, MdnsPort, TransportError};

/// Why a computer isn't announced.
#[derive(Debug, thiserror::Error)]
pub enum AnnounceError {
    #[error(transparent)]
    Networks(#[from] NetworkError),
    #[error(transparent)]
    Transport(#[from] TransportError),
    /// The daemon sent the announcement on no network.
    #[error("couldn't announce this computer on the network")]
    NotSent,
    /// The announcement ended by itself.
    #[error("announcing this computer on the network ended")]
    Ended,
}

/// A computer announced on the networks its person chose. Dropping it
/// withdraws the announcement; [`Announcement::stop`] waits for that too.
pub struct Announcement {
    key: KeyHash,
    port: u16,
    chosen: ChosenNetwork,
    networks: Arc<NetworkLister>,
    mdns_port: MdnsPort,
    /// What is announced now: none while the choice gives no address, and
    /// after a failure to announce.
    announced: Option<Announced>,
}

/// One set of addresses announced, by a daemon of its own.
struct Announced {
    daemon: Daemon,
    /// The daemon's news, which ends when the daemon does.
    news: Receiver<DaemonEvent>,
    addresses: Vec<Ipv4Addr>,
}

impl Announced {
    /// Whether these addresses are announced, by a daemon that still runs.
    fn still_at(&self, addresses: &[Ipv4Addr]) -> bool {
        self.addresses == addresses && !self.news.is_disconnected()
    }
}

impl Announcement {
    /// Announce that the computer with the key `key` is the hash of answers at
    /// `port`, on the addresses `chosen` gives of the ones `networks` lists.
    ///
    /// While the choice gives none, such as when the network chosen isn't
    /// connected, is a VPN's point-to-point link, or the choice is this machine
    /// alone, nothing is announced and the announcement waits for
    /// [`Self::networks_changed`].
    pub async fn start(
        key: KeyHash,
        port: u16,
        chosen: ChosenNetwork,
        networks: Arc<NetworkLister>,
        mdns_port: MdnsPort,
    ) -> Result<Self, AnnounceError> {
        let mut announcement = Self { key, port, chosen, networks, mdns_port, announced: None };
        announcement.networks_changed().await?;
        Ok(announcement)
    }

    /// An address of this machine came, changed or went
    /// ([`bae_networks::AddressChanges`]): read them again, and announce the
    /// ones the choice gives now. After a failure nothing new is announced, and
    /// a later call tries again.
    pub async fn networks_changed(&mut self) -> Result<(), AnnounceError> {
        let addresses = match self.addresses() {
            Ok(addresses) => addresses,
            Err(error) => {
                if let Err(kept) = self.withdraw().await {
                    warn!("the announcement could not be withdrawn: {kept}");
                }
                return Err(error.into());
            }
        };
        if self.announced.as_ref().is_some_and(|announced| announced.still_at(&addresses)) {
            return Ok(());
        }
        // A daemon keeps each interface it was ever told of, so a new set of
        // addresses gets a new one. Peers hear the old addresses go and the
        // new ones come. Two daemons would announce under the same names, so
        // the new one waits for the old one's end.
        self.withdraw().await?;
        if !addresses.is_empty() {
            self.announced = Some(self.announce(addresses).await?);
        }
        Ok(())
    }

    /// Whether anything is announced: not while the choice gives no address that
    /// multicast reaches, nor after a failure.
    pub fn announces(&self) -> bool {
        self.announced.is_some()
    }

    /// Wait until the announcement ends by itself, and say so. Nothing is
    /// announced then, and [`Self::networks_changed`] announces again.
    pub async fn ended(&mut self) -> AnnounceError {
        let Some(announced) = &self.announced else {
            // Nothing is announced, so nothing can end.
            return std::future::pending().await;
        };
        while let Ok(news) = announced.news.recv_async().await {
            debug!("announcing this computer: {news:?}");
        }
        self.announced = None;
        AnnounceError::Ended
    }

    /// Withdraw the announcement, and wait until the network has been told.
    pub async fn stop(mut self) {
        if let Err(error) = self.withdraw().await {
            warn!("the network could not be told that this computer has gone: {error}");
        }
    }

    /// Withdraw what is announced. When that fails, it is announced still.
    async fn withdraw(&mut self) -> Result<(), TransportError> {
        if let Some(announced) = &self.announced {
            announced.daemon.stop().await?;
            self.announced = None;
        }
        Ok(())
    }

    /// The addresses the choice gives now that multicast reaches.
    fn addresses(&self) -> Result<Vec<Ipv4Addr>, NetworkError> {
        match self.chosen.reach((self.networks)()) {
            Ok(reach) => {
                let (reached, unreached): (Vec<_>, Vec<_>) =
                    reach.network_addresses().iter().partition(|network| !network.point_to_point);
                for network in unreached {
                    info!(
                        "nothing is found by multicast on {}, so this computer isn't announced on it",
                        network.interface
                    );
                }
                Ok(reached.into_iter().map(|network| network.address).collect())
            }
            Err(NoReach::NotConnected { interface }) => {
                info!("{interface} has no address, so this computer isn't announced on it");
                Ok(Vec::new())
            }
            Err(NoReach::Unread(error)) => Err(error),
        }
    }

    /// What the network is told: the names and the record, which come from the
    /// key's hash, the port and `addresses`.
    fn service(&self, addresses: &[Ipv4Addr]) -> mdns_sd::Result<ServiceInfo> {
        let label = self.key.label();
        let addresses: Vec<IpAddr> = addresses.iter().copied().map(IpAddr::V4).collect();
        // An interface that goes and comes back with its address is announced
        // on again (`enable_addr_auto`).
        let mut service = ServiceInfo::new(
            &COMPUTER.in_local_domain(),
            label,
            &format!("{label}.local."),
            &addresses[..],
            self.port,
            &self.key.txt()[..],
        )?
        .enable_addr_auto();
        // No other computer has these names, so the daemon needs no probe to
        // check that they are free.
        service.set_requires_probe(false);
        Ok(service)
    }

    async fn announce(&self, addresses: Vec<Ipv4Addr>) -> Result<Announced, AnnounceError> {
        let service = self.service(&addresses).map_err(TransportError::from)?;
        let daemon = Daemon::start(self.mdns_port, &Interfaces::At(addresses.clone()))?;
        check_sends(self.mdns_port, &addresses)?;
        let news = daemon.announce(service).await?;
        Ok(Announced { daemon, news, addresses })
    }

    #[cfg(test)]
    pub(crate) fn end_by_itself(&self) {
        self.announced.as_ref().expect("something is announced").daemon.end_by_itself();
    }
}

#[cfg(test)]
#[path = "announcement_tests.rs"]
mod tests;
