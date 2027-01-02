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

use crate::key_hash::COMPUTER;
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
    /// shares it with the daemons of the test. What the test sends itself goes
    /// out from it.
    reserved: UdpSocket,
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
        Self { reserved, port: MdnsPort(port), listed: Arc::new(Mutex::new(Ok(listed.to_vec()))) }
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

    /// Send the response of a computer with the key `key` is the hash of, which
    /// answers at [`FIRST`]: an announcement, or a goodbye when `ttl` is 0.
    pub(crate) fn send_response(&self, key: &KeyHash, ttl: u32) {
        let socket = socket2::SockRef::from(&self.reserved);
        socket.set_multicast_if_v4(&FIRST).unwrap();
        let group = SocketAddrV4::new(crate::mdns::GROUP, self.port.0);
        self.reserved.send_to(&response(key, ttl), group).unwrap();
    }

    pub(crate) fn search(&self, key: &KeyHash) -> KeySearch {
        KeySearch::start(key.clone(), &self.transport(), &Diagnostics::noop())
            .expect("loopback can be searched")
    }
}

/// The DNS message of an mDNS response with the PTR, SRV, TXT and A records of
/// the computer with the key `key` is the hash of, each with the time to live
/// `ttl`.
fn response(key: &KeyHash, ttl: u32) -> Vec<u8> {
    const A: u16 = 1;
    const PTR: u16 = 12;
    const TXT: u16 = 16;
    const SRV: u16 = 33;
    const IN: u16 = 1;
    /// The record replaces the others of its name and type.
    const UNIQUE: u16 = 0x8000 | IN;

    let service_type = COMPUTER.in_local_domain();
    let instance = name(&format!("{}.{service_type}", key.label()));
    let host = name(&format!("{}.local.", key.label()));
    let service_type = name(&service_type);
    // No priority and no weight, then the port and the host.
    let served = [&[0; 4], &SERVED.to_be_bytes()[..], &host].concat();
    let txt = key.txt().iter().flat_map(|(key, value)| text(&format!("{key}={value}"))).collect();
    let records: [(&[u8], u16, u16, Vec<u8>); 4] = [
        (&service_type, PTR, IN, instance.clone()),
        (&instance, SRV, UNIQUE, served),
        (&instance, TXT, UNIQUE, txt),
        (&host, A, UNIQUE, FIRST.octets().to_vec()),
    ];

    // An authoritative response with four answers.
    let mut message = vec![0, 0, 0x84, 0, 0, 0, 0, 4, 0, 0, 0, 0];
    for (name, kind, class, data) in records {
        message.extend(name);
        message.extend(kind.to_be_bytes());
        message.extend(class.to_be_bytes());
        message.extend(ttl.to_be_bytes());
        message.extend(u16::try_from(data.len()).unwrap().to_be_bytes());
        message.extend(data);
    }
    message
}

/// A DNS name as a message has it: each label after its length, then an empty
/// one.
fn name(dotted: &str) -> Vec<u8> {
    dotted.split('.').flat_map(text).collect()
}

/// `text` after its length, in one byte.
fn text(text: &str) -> Vec<u8> {
    [&[u8::try_from(text.len()).unwrap()], text.as_bytes()].concat()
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
