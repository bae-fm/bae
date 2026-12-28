//! Loopback ports for tests that name a port before anything listens on it.
//!
//! A port read from a listener that is then dropped is free for any program to
//! take, so a test that uses it later, for a server to listen on or for a
//! connect that must be refused, fails when another program takes it first. A
//! [`ReservedPort`] keeps a connection open on the port and no listener: a
//! server still binds it, a connect to it is refused while no server listens,
//! and the system gives it to no program that asks for a free port or connects
//! out.

use std::net::{Ipv4Addr, TcpListener, TcpStream};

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

#[cfg(test)]
mod tests {
    use std::io::ErrorKind;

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
}
