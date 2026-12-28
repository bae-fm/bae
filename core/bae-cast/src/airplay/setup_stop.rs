//! The end of the connections to AirPlay receivers that are still setting up,
//! which a library's close brings: a pairing can wait a minute for the
//! receiver's owner, and a session's handshake waits on each reply. Shutting a
//! connection's socket down ends the read or write its thread is blocked in.

use std::collections::HashMap;
use std::io;
use std::net::{Shutdown, TcpStream};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// Ends the setups it watches. Clones share it.
#[derive(Clone)]
pub(crate) struct SetupStop(Arc<Mutex<Setups>>);

#[derive(Default)]
struct Setups {
    ended: bool,
    next: u64,
    watched: HashMap<u64, TcpStream>,
}

/// One connection's setup, watched until this is dropped. A session drops it
/// once it is set up, so that its TEARDOWN still reaches the receiver, and a
/// pairing by code drops it before it sends a request made from the code, so
/// that the pairing runs to its end.
pub(crate) struct SetupWatch {
    stop: SetupStop,
    number: u64,
}

impl SetupStop {
    pub(crate) fn new() -> Self {
        Self(Default::default())
    }

    /// Watch the setup on `stream`, or refuse it once the setups have ended.
    pub(crate) fn watch(&self, stream: &TcpStream) -> io::Result<SetupWatch> {
        let stream = stream.try_clone()?;
        let mut setups = self.setups();
        if setups.ended {
            return Err(io::Error::new(
                io::ErrorKind::ConnectionAborted,
                "bae is closing casting, so it sets up no receiver",
            ));
        }
        let number = setups.next;
        setups.next += 1;
        setups.watched.insert(number, stream);
        Ok(SetupWatch { stop: self.clone(), number })
    }

    /// End each setup under way, and refuse each later one.
    pub(crate) fn end(&self) {
        let mut setups = self.setups();
        setups.ended = true;
        for stream in setups.watched.values() {
            if let Err(error) = stream.shutdown(Shutdown::Both) {
                // The receiver closed it first.
                tracing::debug!("an AirPlay connection was already closed: {error}");
            }
        }
    }

    /// The map is whole after any panic: each change to it is one call.
    fn setups(&self) -> MutexGuard<'_, Setups> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for SetupWatch {
    fn drop(&mut self) {
        self.stop.setups().watched.remove(&self.number);
    }
}
