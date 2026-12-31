//! The local network the tests announce and search on: loopback alone, on a
//! UDP port of the test's own, so nothing leaves the machine and no service
//! outside the test is found.

use std::collections::BTreeSet;
use std::io;
use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};
use std::sync::{Arc, Mutex};

use bae_diagnostics::Diagnostics;
use bae_networks::{ChosenNetwork, NetworkAddress, NetworkError, NetworkLister};
use bae_util::test_channels::HANG_GUARD;

use crate::transport::{Interfaces, MdnsPort, Transport};
use crate::{AnnounceError, Announcement, KeyHash, KeySearch};

pub(crate) const FIRST: Ipv4Addr = Ipv4Addr::LOCALHOST;
/// Another address in loopback's network, which its interface carries
/// announcements of.
pub(crate) const SECOND: Ipv4Addr = Ipv4Addr::new(127, 0, 0, 2);

/// The port the announced computer answers at.
pub(crate) const SERVED: u16 = 4870;

type Listed = Result<Vec<(&'static str, Ipv4Addr)>, &'static str>;

pub(crate) struct TestNetwork {
    /// Keeps the port from being given to anyone who asks for a free one, and
    /// shares it with the daemons of the test.
    _reserved: UdpSocket,
    pub(crate) port: MdnsPort,
    listed: Arc<Mutex<Listed>>,
}

/// A port that no other socket can open while the socket is kept.
pub(crate) fn exclusive_port() -> (UdpSocket, MdnsPort) {
    let socket = socket2::Socket::new(socket2::Domain::IPV4, socket2::Type::DGRAM, None).unwrap();
    #[cfg(windows)]
    socket.set_exclusive_address(true).unwrap();
    socket.bind(&SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 0).into()).expect("a free port");
    let socket = UdpSocket::from(socket);
    let port = socket.local_addr().unwrap().port();
    (socket, MdnsPort(port))
}

impl TestNetwork {
    pub(crate) fn new(listed: &[(&'static str, Ipv4Addr)]) -> Self {
        // The socket asks for its port before it agrees to share it, since the
        // system can give one free port to two sockets that share theirs. On
        // Windows a socket shares its port unless it refuses to.
        let reserved = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).expect("a free port");
        #[cfg(unix)]
        {
            let shared = socket2::SockRef::from(&reserved);
            shared.set_reuse_address(true).unwrap();
            shared.set_reuse_port(true).unwrap();
        }
        let port = reserved.local_addr().unwrap().port();
        Self {
            _reserved: reserved,
            port: MdnsPort(port),
            listed: Arc::new(Mutex::new(Ok(listed.to_vec()))),
        }
    }

    /// The machine's addresses are these from now on.
    pub(crate) fn list(&self, listed: Listed) {
        *self.listed.lock().unwrap() = listed;
    }

    pub(crate) fn lister(&self) -> Arc<NetworkLister> {
        let listed = self.listed.clone();
        Arc::new(move || match &*listed.lock().unwrap() {
            Ok(listed) => Ok(listed
                .iter()
                .map(|(interface, address)| NetworkAddress {
                    interface: interface.to_string(),
                    address: *address,
                    point_to_point: interface.starts_with("utun"),
                })
                .collect()),
            Err(error) => Err(NetworkError::Read(io::Error::other(*error))),
        })
    }

    pub(crate) fn transport(&self) -> Transport {
        Transport { port: self.port, interfaces: Interfaces::At(vec![FIRST]) }
    }

    pub(crate) async fn announce(
        &self,
        key: &KeyHash,
        chosen: ChosenNetwork,
    ) -> Result<Announcement, AnnounceError> {
        self.announce_port(key, SERVED, chosen).await
    }

    pub(crate) async fn announce_port(
        &self,
        key: &KeyHash,
        served: u16,
        chosen: ChosenNetwork,
    ) -> Result<Announcement, AnnounceError> {
        Announcement::start(key.clone(), served, chosen, self.lister(), self.port).await
    }

    pub(crate) fn search(&self, key: &KeyHash) -> KeySearch {
        KeySearch::start(key.clone(), &self.transport(), &Diagnostics::noop())
            .expect("loopback can be searched")
    }
}

/// Wait until the search finds the computer at `addresses` and no others.
pub(crate) async fn found_at(search: &mut KeySearch, addresses: &[Ipv4Addr]) {
    found_at_port(search, addresses, SERVED).await;
}

pub(crate) async fn found_at_port(search: &mut KeySearch, addresses: &[Ipv4Addr], served: u16) {
    let wanted: BTreeSet<SocketAddrV4> =
        addresses.iter().map(|address| SocketAddrV4::new(*address, served)).collect();
    tokio::time::timeout(HANG_GUARD, async {
        while search.next().await.expect("the search runs") != wanted {}
    })
    .await
    .unwrap_or_else(|_| panic!("the search never found the computer at {addresses:?} alone"));
}
