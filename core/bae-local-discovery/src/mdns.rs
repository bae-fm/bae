//! bae's own mDNS: the daemon that browses and announcements run on, and the
//! browse.

use std::collections::BTreeSet;
use std::net::{IpAddr, Ipv4Addr, SocketAddrV4};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use bae_diagnostics::Diagnostics;
#[cfg(desktop)]
use mdns_sd::{DaemonEvent, ServiceInfo};
use mdns_sd::{DaemonStatus, IfKind, IfPredicate, Receiver, ServiceDaemon, ServiceEvent};
use tracing::{debug, warn};

use crate::advert::{ChangeSource, ServiceChange, ServiceType};
#[cfg(desktop)]
use crate::announcement::AnnounceError;
use crate::transport::{Interfaces, MdnsPort, Transport, TransportError};

/// The IPv4 group mDNS is sent to.
pub(crate) const GROUP: Ipv4Addr = Ipv4Addr::new(224, 0, 0, 251);

/// A running mDNS daemon, which shuts down when this drops.
pub(crate) struct Daemon(ServiceDaemon);

impl Daemon {
    /// Start a daemon that speaks mDNS on `port` and `interfaces`.
    ///
    /// The daemon runs on, hearing nobody, when it can't join the group, or
    /// when it opens its IPv6 socket alone: bae speaks mDNS over IPv4. So this
    /// opens and joins with a socket of its own first, and fails when that
    /// does.
    #[expect(
        clippy::disallowed_methods,
        reason = "this is the one place that makes an mDNS daemon, on the port and the interfaces its caller names: a test names a port of its own and loopback"
    )]
    pub(crate) fn start(port: MdnsPort, interfaces: &Interfaces) -> Result<Self, TransportError> {
        check(port, interfaces)?;
        let daemon = Self(ServiceDaemon::new_with_port(port.0)?);
        if let Interfaces::At(addresses) = interfaces {
            // Each interface is chosen until something refuses it.
            let addresses = addresses.clone();
            daemon.0.disable_interface(IfKind::Predicate(IfPredicate::new(move |interface| {
                match interface.ip() {
                    IpAddr::V4(address) => !addresses.contains(&address),
                    IpAddr::V6(_) => true,
                }
            })))?;
        }
        Ok(daemon)
    }

    /// The events of a browse for `service_type`.
    fn browse(&self, service_type: ServiceType) -> mdns_sd::Result<Receiver<ServiceEvent>> {
        self.0.browse(&service_type.in_local_domain())
    }

    /// Wait until the browses that were asked for have begun. The daemon does
    /// what it is told in turn, so once it answers this as running it has
    /// begun them. It fails for a daemon that has ended.
    fn has_browsed(&self) -> mdns_sd::Result<()> {
        match self.0.status()?.recv() {
            Ok(DaemonStatus::Running(_)) => Ok(()),
            _ => Err(mdns_sd::Error::DaemonShutdown),
        }
    }

    /// Announce `service`, and return the daemon's news once it has. The news
    /// ends when the daemon does.
    #[cfg(desktop)]
    pub(crate) async fn announce(
        &self,
        service: ServiceInfo,
    ) -> Result<Receiver<DaemonEvent>, AnnounceError> {
        let mdns = |error: mdns_sd::Error| AnnounceError::Transport(error.into());
        let news = self.0.monitor().map_err(mdns)?;
        self.0.register(service).map_err(mdns)?;
        // The daemon does what it is told in turn, so once it answers this it
        // has announced the service, or could not.
        let answered = self.0.status().map_err(mdns)?.recv_async().await;
        if answered.is_err() {
            return Err(AnnounceError::Ended);
        }
        let mut sent = false;
        for event in news.try_iter() {
            match event {
                DaemonEvent::Announce(..) => sent = true,
                DaemonEvent::Error(error) => return Err(mdns(error)),
                other => debug!("announcing this computer: {other:?}"),
            }
        }
        if sent {
            Ok(news)
        } else {
            Err(AnnounceError::NotSent)
        }
    }

    /// Shut down, without waiting for the end. One that has already ended has
    /// nothing left to do.
    fn shut_down(&self) {
        match self.0.shutdown() {
            Ok(_) | Err(mdns_sd::Error::DaemonShutdown) => {}
            Err(error) => warn!("the mDNS daemon could not be told to stop: {error}"),
        }
    }

    /// Shut down, telling the network that what was announced is gone, and
    /// wait until that is sent. A daemon that couldn't be told runs on.
    #[cfg(desktop)]
    pub(crate) async fn stop(&self) -> Result<(), TransportError> {
        match self.0.shutdown() {
            // The daemon answers once it has sent its goodbyes. An answer that
            // never comes means its thread ended, which is a stop as well.
            Ok(stopped) => {
                if stopped.recv_async().await.is_err() {
                    debug!("the mDNS daemon ended before it said it had stopped");
                }
                Ok(())
            }
            Err(mdns_sd::Error::DaemonShutdown) => Ok(()),
            Err(error) => Err(error.into()),
        }
    }

    /// End the daemon with its owner not having asked, as a failure in it
    /// does.
    #[cfg(test)]
    pub(crate) fn end_by_itself(&self) {
        self.0.shutdown().expect("the daemon runs");
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        self.shut_down();
    }
}

/// Open a socket as the daemon does and join the group on each of
/// `interfaces`. One that refuses leaves the others to work on, so this fails
/// when each refuses. The daemon leaves point-to-point links out, and so does
/// this. A machine on no network has none to join on, and the daemon follows
/// the ones it gets.
fn check(port: MdnsPort, interfaces: &Interfaces) -> Result<(), TransportError> {
    let addresses = reached(interfaces)?;
    let socket = open(port).map_err(|error| TransportError::Port { port: port.0, error })?;
    let mut refused = None;
    let mut joined = false;
    for address in addresses {
        match socket.join_multicast_v4(&GROUP, &address) {
            Ok(()) => joined = true,
            Err(error) => {
                warn!("couldn't join the mDNS group at {address}: {error}");
                refused = Some(error);
            }
        }
    }
    match refused {
        Some(error) if !joined => Err(TransportError::Group(error)),
        _ => Ok(()),
    }
}

/// Send a query that asks nothing from each of `addresses`, and fail when each
/// send does: the daemon tells nobody that the system refused to send.
///
/// A browse goes without this check. The first one on a Mac or an iPhone makes
/// the system ask the person, and sends can fail until they answer, so a check
/// would end the browse that made the system ask.
#[cfg(desktop)]
pub(crate) fn check_sends(port: MdnsPort, addresses: &[Ipv4Addr]) -> Result<(), TransportError> {
    /// The header of a DNS message with no question and no answer.
    const NO_QUESTION: [u8; 12] = [0; 12];
    let socket = open(port).map_err(|error| TransportError::Port { port: port.0, error })?;
    let group = SocketAddrV4::new(GROUP, port.0).into();
    let mut refused = Vec::new();
    let mut sent = false;
    for address in addresses {
        let send =
            socket.set_multicast_if_v4(address).and_then(|()| socket.send_to(&NO_QUESTION, &group));
        match send {
            Ok(_) => sent = true,
            Err(error) => {
                warn!("couldn't send mDNS from {address}: {error}");
                refused.push(error);
            }
        }
    }
    match TransportError::unsent(refused) {
        Some(error) if !sent => Err(error),
        _ => Ok(()),
    }
}

/// Whether macOS doesn't let bae use the local network, where `transport`
/// browses. Other desktops ask nobody.
#[cfg(desktop)]
pub(crate) fn not_allowed(transport: &Transport) -> bool {
    let sent = reached(&transport.interfaces)
        .map_err(TransportError::from)
        .and_then(|addresses| check_sends(transport.port, &addresses));
    match sent {
        Ok(()) => false,
        Err(TransportError::NotAllowed(_)) => true,
        Err(error) => {
            debug!("whether bae may use the local network is unknown: {error}");
            false
        }
    }
}

/// The addresses of `interfaces` that multicast reaches.
fn reached(interfaces: &Interfaces) -> Result<Vec<Ipv4Addr>, bae_networks::NetworkError> {
    match interfaces {
        Interfaces::Every => {
            let listed = bae_networks::machine_addresses()?;
            let reached = listed.into_iter().filter(|network| !network.point_to_point);
            Ok(reached.map(|network| network.address).collect())
        }
        Interfaces::At(addresses) => Ok(addresses.clone()),
    }
}

/// A socket on `port`, shared with the other programs that speak mDNS there.
fn open(port: MdnsPort) -> std::io::Result<socket2::Socket> {
    let socket = socket2::Socket::new(socket2::Domain::IPV4, socket2::Type::DGRAM, None)?;
    socket.set_reuse_address(true)?;
    #[cfg(unix)]
    if let Err(error) = socket.set_reuse_port(true) {
        // The daemon goes on without it as well, and the bind decides.
        debug!("the system shares no ports between sockets: {error}");
    }
    socket.bind(&SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, port.0).into())?;
    Ok(socket)
}

/// Whether a browse is being stopped, or has ended by itself.
struct Ending {
    stopping: AtomicBool,
    ended: AtomicBool,
}

/// A live browse of some service types over bae's own mDNS: one daemon, with
/// a browse for each type.
pub struct MdnsBrowse {
    /// Runs the browses until this drops.
    daemon: Daemon,
    ending: Arc<Ending>,
}

impl MdnsBrowse {
    /// Browse for `types`, and give the changes of each through a source of
    /// its own. A type that can't be browsed for is logged under `label` and
    /// has no source; when that is each of them, the start fails.
    pub fn start(
        label: &str,
        types: &[ServiceType],
        transport: &Transport,
        _diagnostics: &Diagnostics,
    ) -> Result<(Self, Vec<(ServiceType, ChangeSource)>), TransportError> {
        let daemon = Daemon::start(transport.port, &transport.interfaces)?;
        let ending =
            Arc::new(Ending { stopping: AtomicBool::new(false), ended: AtomicBool::new(false) });
        let mut sources: Vec<(ServiceType, ChangeSource)> = Vec::new();
        let mut refused = None;
        for &service_type in types {
            match daemon.browse(service_type) {
                Ok(events) => sources.push((service_type, source(events, ending.clone()))),
                Err(error) => {
                    warn!("{label}: failed to browse {service_type}: {error}");
                    refused = Some(error);
                }
            }
        }
        match refused {
            Some(error) if sources.is_empty() => Err(error.into()),
            _ => Ok((Self { daemon, ending }, sources)),
        }
    }

    /// Wait until the browses have begun: each announcement from then on
    /// reaches them.
    ///
    /// The sources have to be read meanwhile. The daemon ends the browse of a
    /// source that has no room for its next event.
    pub(crate) fn has_begun(&self) -> Result<(), TransportError> {
        Ok(self.daemon.has_browsed()?)
    }

    /// Whether a source of the browse has ended by itself, once it has reported
    /// each service it found as gone. The others end too when the daemon did,
    /// and read on when that source alone fell behind.
    pub fn has_ended(&self) -> bool {
        self.ending.ended.load(Ordering::Acquire)
    }

    /// Stop browsing. Each source ends, and reports nothing as gone.
    pub fn stop(self) {
        drop(self);
    }

    #[cfg(test)]
    pub(crate) fn end_by_itself(&self) {
        self.daemon.end_by_itself();
    }
}

impl Drop for MdnsBrowse {
    fn drop(&mut self) {
        // The daemon drops after this, which closes each source's events, and
        // the source looks here to tell a stop from a failure.
        self.ending.stopping.store(true, Ordering::Release);
    }
}

/// The changes of one service type, read from its events. The events end when
/// the daemon does, or when the source fell so far behind that the daemon ended
/// its browse. Unless the browse was being stopped, nothing can confirm the
/// services then, so each is reported as gone before the source ends.
fn source(events: Receiver<ServiceEvent>, ending: Arc<Ending>) -> ChangeSource {
    let mut found = BTreeSet::new();
    let mut ended = false;
    Box::new(move || loop {
        if ended {
            let gone = found.pop_first();
            if gone.is_none() {
                ending.ended.store(true, Ordering::Release);
            }
            return gone.map(|fullname| ServiceChange::Removed { fullname });
        }
        let Ok(event) = events.recv() else {
            if ending.stopping.load(Ordering::Acquire) {
                return None;
            }
            warn!("the mDNS browse ended by itself");
            ended = true;
            continue;
        };
        // Events that make no change are skipped, so a call returns a change
        // or the end of the browse.
        let Some(change) = ServiceChange::from_mdns(event) else { continue };
        match &change {
            ServiceChange::Resolved(advert) => {
                found.insert(advert.fullname.clone());
            }
            ServiceChange::Removed { fullname } => {
                found.remove(fullname);
            }
        }
        return Some(change);
    })
}
