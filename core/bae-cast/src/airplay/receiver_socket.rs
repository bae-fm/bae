//! The TCP connection to an AirPlay receiver, whose waits a library's close
//! ends: a connect to a receiver that answers nothing waits ten seconds, a
//! pairing can wait a minute for the receiver's owner, each request waits for
//! its reply, and a write waits for a receiver that takes no bytes.
//!
//! The socket never blocks in a call to the system. An operation that can't go
//! on at once waits for the socket and for the close together, on a poll the
//! close wakes, which ends the wait alike on every platform. Shutting a socket
//! down does not: on Windows it leaves a read already under way blocked.
//!
//! Once the close has given up a connection's waits, an operation that can go
//! on at once still does, so that a session's TEARDOWN reaches its receiver.

use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use mio::net::TcpStream;
use mio::{Events, Interest, Poll, Token, Waker};

/// How long the control connection waits on the receiver — to connect, to take
/// a request or to reply — before the operation fails. A receiver on the local
/// network answers well within it.
pub(crate) const CONTROL_TIMEOUT: Duration = Duration::from_secs(10);

const SOCKET: Token = Token(0);
const CLOSE: Token = Token(1);

/// Ends the waits of the connections it watches. Clones share it.
#[derive(Clone)]
pub(crate) struct ReceiverStop(Arc<Mutex<Waits>>);

#[derive(Default)]
struct Waits {
    ended: bool,
    next: u64,
    /// What wakes each watched connection's poll, once it has one.
    watched: HashMap<u64, Option<Waker>>,
}

/// Keeps one connection's waits ending with [`ReceiverStop::end`] until this is
/// dropped. A pairing by code [releases](ReceiverWatch::release) it before it
/// sends a request made from the code, so that the pairing runs to its end.
pub(crate) struct ReceiverWatch {
    stop: ReceiverStop,
    number: u64,
}

/// A TCP connection to a receiver, which one thread drives.
pub(crate) struct ReceiverSocket {
    stream: TcpStream,
    poll: Poll,
    events: Events,
    /// Whether the close has woken the poll, which gives up every later wait.
    given_up: bool,
}

impl ReceiverStop {
    pub(crate) fn new() -> Self {
        Self(Default::default())
    }

    /// Watch a connection about to be made. Refused once the waits have
    /// ended.
    pub(crate) fn watch(&self) -> io::Result<ReceiverWatch> {
        let mut waits = self.waits();
        if waits.ended {
            return Err(closing());
        }
        let number = waits.next;
        waits.next += 1;
        waits.watched.insert(number, None);
        Ok(ReceiverWatch { stop: self.clone(), number })
    }

    /// End each wait under way and each later one, and refuse each later
    /// connection.
    pub(crate) fn end(&self) {
        let mut waits = self.waits();
        waits.ended = true;
        for waker in waits.watched.values().flatten() {
            wake(waker);
        }
    }

    /// The map is whole after any panic: each change to it is one call.
    fn waits(&self) -> MutexGuard<'_, Waits> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn wake(waker: &Waker) {
    // Without the wake the wait still ends, at its limit.
    if let Err(error) = waker.wake() {
        tracing::warn!("couldn't end a wait on an AirPlay receiver: {error}");
    }
}

/// The error inside each [`io::Error`] that the end of the waits makes.
#[derive(Debug, thiserror::Error)]
#[error("bae is closing casting, so it waits for no receiver")]
struct GaveUp;

/// Why a wait the close ended, or a connection it refused, failed.
fn closing() -> io::Error {
    io::Error::new(io::ErrorKind::ConnectionAborted, GaveUp)
}

/// `done`, the outcome of the request `step` of a running session, except that
/// a request whose wait the close ended has not failed: bae gave up on its
/// reply. Each other failure stays one.
pub(crate) fn unless_given_up<E: std::error::Error + 'static>(
    step: &'static str,
    done: Result<(), E>,
) -> Result<(), E> {
    match done {
        Err(error) if given_up(&error) => {
            tracing::debug!("bae gave up on an AirPlay {step}: {error}");
            Ok(())
        }
        done => done,
    }
}

/// Whether the end of the waits made `error`, or what caused it.
fn given_up(error: &(dyn std::error::Error + 'static)) -> bool {
    std::iter::successors(Some(error), |error| error.source()).any(|error| {
        error
            .downcast_ref::<io::Error>()
            .and_then(io::Error::get_ref)
            .is_some_and(|inner| inner.is::<GaveUp>())
    })
}

impl ReceiverWatch {
    /// Run `flush`, a running session's FLUSH, unless the waits have ended. A
    /// closing session sends none: its TEARDOWN follows, and a FLUSH's reply
    /// left unread as the connection closes would reset it, which can lose the
    /// TEARDOWN.
    pub(crate) fn flush_unless_ended<E: std::error::Error + 'static>(
        &self,
        flush: impl FnOnce() -> Result<(), E>,
    ) -> Result<(), E> {
        if self.stop.waits().ended {
            return Ok(());
        }
        unless_given_up("FLUSH", flush())
    }

    /// Stop watching, so that no later end of the waits reaches the
    /// connection. Fails once they have ended: the close may have woken the
    /// connection already, so what the caller was about to send would be
    /// abandoned halfway.
    pub(crate) fn release(self) -> io::Result<()> {
        let mut waits = self.stop.waits();
        if waits.ended {
            return Err(closing());
        }
        // Removed under the lock that `end` wakes under.
        waits.watched.remove(&self.number);
        Ok(())
    }

    /// Have the end of the waits wake the connection's poll with `waker`, at
    /// once if they have already ended.
    fn wakes(&self, waker: Waker) {
        let mut waits = self.stop.waits();
        if waits.ended {
            wake(&waker);
        }
        waits.watched.insert(self.number, Some(waker));
    }
}

impl Drop for ReceiverWatch {
    fn drop(&mut self) {
        self.stop.waits().watched.remove(&self.number);
    }
}

impl ReceiverSocket {
    /// Connect to `addr`, giving up after [`CONTROL_TIMEOUT`]. `watch` ends the
    /// connection's waits, this one among them.
    pub(crate) fn connect(addr: SocketAddr, watch: &ReceiverWatch) -> io::Result<Self> {
        let poll = Poll::new()?;
        watch.wakes(Waker::new(poll.registry(), CLOSE)?);
        let mut stream = TcpStream::connect(addr)?;
        poll.registry().register(&mut stream, SOCKET, Interest::WRITABLE)?;
        let events = Events::with_capacity(4);
        let mut socket = ReceiverSocket { stream, poll, events, given_up: false };
        socket.when_ready(Interest::WRITABLE, CONTROL_TIMEOUT, |stream, events| {
            // Windows names the peer while the connect is still under way, so
            // the connect has ended only once the poll reports the socket.
            if !events.iter().any(|event| event.token() == SOCKET) {
                return Err(io::ErrorKind::WouldBlock.into());
            }
            if let Some(error) = stream.take_error()? {
                return Err(error);
            }
            match stream.peer_addr() {
                Ok(_) => Ok(()),
                Err(error) if error.kind() == io::ErrorKind::NotConnected => {
                    Err(io::ErrorKind::WouldBlock.into())
                }
                Err(error) => Err(error),
            }
        })?;
        socket.stream.set_nodelay(true).ok();
        Ok(socket)
    }

    /// A connection that no close ends, for a test of what goes over it.
    #[cfg(test)]
    pub(crate) fn unwatched(addr: SocketAddr) -> io::Result<Self> {
        Self::connect(addr, &ReceiverStop::new().watch()?)
    }

    /// Give the system bytes to send until it takes no more, as it does for a
    /// receiver that stopped reading.
    #[cfg(test)]
    pub(crate) fn fill_send_buffer(&mut self) {
        while (&self.stream).write(&[0u8; 64 * 1024]).is_ok() {}
    }

    /// The address the receiver sees this device at.
    pub(crate) fn local_addr(&self) -> io::Result<SocketAddr> {
        self.stream.local_addr()
    }

    /// Wait until there are bytes to read or the receiver has closed, and
    /// return true, or until `limit` passes, and return false.
    pub(crate) fn readable_within(&mut self, limit: Duration) -> io::Result<bool> {
        let peeked =
            self.when_ready(Interest::READABLE, limit, |stream, _| stream.peek(&mut [0u8; 1]));
        match peeked {
            Ok(_) => Ok(true),
            Err(error) if error.kind() == io::ErrorKind::TimedOut => Ok(false),
            Err(error) => Err(error),
        }
    }

    /// Run `operation` until it no longer would block, waiting between tries
    /// for the socket to be ready as `interest` says, for at most `limit`, and
    /// not at all once the close has given the waits up. `operation` is given
    /// what the last wait reported, nothing before the first.
    fn when_ready<T>(
        &mut self,
        interest: Interest,
        limit: Duration,
        mut operation: impl FnMut(&TcpStream, &Events) -> io::Result<T>,
    ) -> io::Result<T> {
        let deadline = Instant::now() + limit;
        self.events.clear();
        loop {
            match operation(&self.stream, &self.events) {
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                done => return done,
            }
            if self.given_up {
                return Err(closing());
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "the receiver did not answer in time",
                ));
            }
            // Ask only for what the operation waits for. On Windows mio asks
            // again for all it was registered with when an operation would
            // block, and a socket that can be written would end each wait to
            // read at once.
            self.poll.registry().reregister(&mut self.stream, SOCKET, interest)?;
            // A close before this poll has left its wake for it to report.
            match self.poll.poll(&mut self.events, Some(left)) {
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                polled => polled?,
            }
            self.given_up = self.events.iter().any(|event| event.token() == CLOSE);
        }
    }
}

impl Read for ReceiverSocket {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.when_ready(Interest::READABLE, CONTROL_TIMEOUT, |mut stream, _| stream.read(buf))
    }
}

impl Write for ReceiverSocket {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.when_ready(Interest::WRITABLE, CONTROL_TIMEOUT, |mut stream, _| stream.write(buf))
    }

    /// Each write hands its bytes to the system at once.
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
#[path = "receiver_socket_tests.rs"]
mod tests;
