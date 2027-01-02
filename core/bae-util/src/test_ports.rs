//! Loopback ports for tests that name a port before anything listens on it.
//!
//! A port read from a listener that is then dropped is free for any program to
//! take, so a test that uses it later, for a server to listen on or for a
//! connect that must be refused, fails when another program takes it first. A
//! [`ReservedPort`] keeps a connection open on the port and no listener: a
//! server still binds it, a connect to it is refused while no server listens,
//! and the system gives it to no program that asks for a free port or connects
//! out.
//!
//! [`shared_udp_port`] does the same for a UDP port that several sockets of one
//! test share.

use std::net::{Ipv4Addr, TcpListener, TcpStream, UdpSocket};

/// A port on `127.0.0.1` that stays the test's while this value lives.
pub struct ReservedPort {
    number: u16,
    /// Both ends of one connection, the accepted one on [`Self::number`].
    _connection: (TcpStream, TcpStream),
}

impl ReservedPort {
    /// Reserve a port the system picks.
    pub fn reserve() -> Self {
        let listener =
            TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("bind a free loopback port");
        let address = listener.local_addr().expect("read the bound port");
        let connected = TcpStream::connect(address).expect("connect to the bound port");
        let (accepted, _) = listener.accept().expect("accept that connection");
        Self { number: address.port(), _connection: (connected, accepted) }
    }

    pub fn number(&self) -> u16 {
        self.number
    }
}

/// A socket on a UDP port that the system picks. While the socket is kept, no
/// other call gets its port, and each socket that asks to share the port before
/// it binds it on every address, as an mDNS daemon does, gets it.
pub fn shared_udp_port() -> UdpSocket {
    #[cfg(unix)]
    {
        // The socket asks for its port before it agrees to share it, since the
        // system can give one free port to two sockets that share theirs.
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).expect("bind a free UDP port");
        let shared = socket2::SockRef::from(&socket);
        shared.set_reuse_address(true).expect("share the port's address");
        shared.set_reuse_port(true).expect("share the port");
        socket
    }
    // Windows refuses a port to a socket that shares it (`SO_REUSEADDR`) when
    // another has it on the same address and did not ask to share it before its
    // own bind. It gives the port out when the other has it on one address and
    // the new one asks for every address. So this socket has the port on one
    // loopback address, which no test uses, since what is sent to that address
    // reaches this socket alone. Two calls get two ports, since neither shares
    // its port on that address. Microsoft's "Using SO_REUSEADDR and
    // SO_EXCLUSIVEADDRUSE" has a table of which binds succeed.
    #[cfg(windows)]
    UdpSocket::bind((Ipv4Addr::new(127, 0, 0, 3), 0)).expect("bind a free UDP port")
}

#[cfg(test)]
mod tests {
    use std::io::ErrorKind;
    use std::net::SocketAddrV4;

    use super::*;

    /// What a test leans on, which differs between systems: nothing answers on
    /// a reserved port, and one listener at a time still binds it.
    #[test]
    fn a_reserved_port_refuses_a_connect_until_a_listener_binds_it() {
        let reserved = ReservedPort::reserve();
        let address = (Ipv4Addr::LOCALHOST, reserved.number());

        let refused = TcpStream::connect(address).expect_err("nothing listens");
        assert_eq!(refused.kind(), ErrorKind::ConnectionRefused, "{refused}");

        let listener = TcpListener::bind(address).expect("a server binds the port");
        let taken = TcpListener::bind(address).expect_err("a server listens on it");
        assert_eq!(taken.kind(), ErrorKind::AddrInUse, "{taken}");
        TcpStream::connect(address).expect("the server is reached");

        drop(listener);
        TcpListener::bind(address).expect("the port binds again once the server is gone");
    }

    /// What the mDNS tests lean on, which differs between systems: two sockets
    /// that share their port bind the one that is kept, and a socket that does
    /// not share is refused.
    #[test]
    fn a_shared_udp_port_is_bound_by_sockets_that_share_it() {
        let kept = shared_udp_port();
        let port = kept.local_addr().expect("read the bound port").port();
        let every_address = SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, port);
        let sharing = || {
            let socket =
                socket2::Socket::new(socket2::Domain::IPV4, socket2::Type::DGRAM, None).unwrap();
            socket.set_reuse_address(true).unwrap();
            #[cfg(unix)]
            socket.set_reuse_port(true).unwrap();
            socket.bind(&every_address.into()).expect("a socket that shares binds the port");
            socket
        };

        let _first = sharing();
        let _second = sharing();

        let alone = UdpSocket::bind(every_address).expect_err("the port is shared, not free");
        assert_eq!(alone.kind(), ErrorKind::AddrInUse, "{alone}");
    }
}
