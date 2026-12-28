//! Serving an axum router until a stop, which every embedded server does.
//!
//! axum's graceful shutdown alone waits for each connection to end by itself,
//! which one whose client stopped reading a response never does. Here the
//! stop ends each connection instead: every read and write of it fails from
//! then on, so what was being served on it is dropped where it stands.

use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::task::{Context, Poll};

use axum::serve::Listener;
use axum::Router;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::{TcpListener, TcpStream};
use tokio_util::sync::{CancellationToken, WaitForCancellationFutureOwned};

/// Serve `router` on `listener` until `stop` is cancelled, which ends every
/// connection where it stands: the stop waits for no client.
pub async fn serve_until(
    listener: TcpListener,
    router: Router,
    stop: CancellationToken,
) -> io::Result<()> {
    let connections = StoppedListener { listener, stop: stop.clone() };
    axum::serve(connections, router).with_graceful_shutdown(stop.cancelled_owned()).await
}

/// A listener whose connections `stop` ends.
struct StoppedListener {
    listener: TcpListener,
    stop: CancellationToken,
}

impl Listener for StoppedListener {
    type Io = StoppedStream;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        let (stream, address) = Listener::accept(&mut self.listener).await;
        (StoppedStream::new(stream, &self.stop), address)
    }

    fn local_addr(&self) -> io::Result<Self::Addr> {
        self.listener.local_addr()
    }
}

/// A connection that fails once its server is told to stop.
struct StoppedStream {
    stream: TcpStream,
    /// The stop, as a read waiting on the client hears it.
    reading: Stop,
    /// The stop, as a write waiting on the client hears it.
    writing: Stop,
}

impl StoppedStream {
    fn new(stream: TcpStream, stop: &CancellationToken) -> Self {
        Self { stream, reading: Stop::of(stop), writing: Stop::of(stop) }
    }
}

/// One direction's wait for the stop.
struct Stop {
    token: CancellationToken,
    cancelled: Pin<Box<WaitForCancellationFutureOwned>>,
}

impl Stop {
    fn of(token: &CancellationToken) -> Self {
        Self { token: token.clone(), cancelled: Box::pin(token.clone().cancelled_owned()) }
    }

    /// `io`, unless the stop has come; a task that `io` leaves waiting is
    /// woken by the stop too.
    fn or<T>(
        &mut self,
        context: &mut Context<'_>,
        io: impl FnOnce(&mut Context<'_>) -> Poll<io::Result<T>>,
    ) -> Poll<io::Result<T>> {
        if self.token.is_cancelled() || self.cancelled.as_mut().poll(context).is_ready() {
            let stopped = io::Error::new(io::ErrorKind::ConnectionAborted, "the server stopped");
            return Poll::Ready(Err(stopped));
        }
        io(context)
    }
}

impl AsyncRead for StoppedStream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let Self { stream, reading, .. } = &mut *self;
        reading.or(context, |context| Pin::new(stream).poll_read(context, buffer))
    }
}

impl AsyncWrite for StoppedStream {
    fn poll_write(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &[u8],
    ) -> Poll<io::Result<usize>> {
        let Self { stream, writing, .. } = &mut *self;
        writing.or(context, |context| Pin::new(stream).poll_write(context, buffer))
    }

    fn poll_write_vectored(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffers: &[io::IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        let Self { stream, writing, .. } = &mut *self;
        writing.or(context, |context| Pin::new(stream).poll_write_vectored(context, buffers))
    }

    fn is_write_vectored(&self) -> bool {
        self.stream.is_write_vectored()
    }

    fn poll_flush(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        let Self { stream, writing, .. } = &mut *self;
        writing.or(context, |context| Pin::new(stream).poll_flush(context))
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        let Self { stream, writing, .. } = &mut *self;
        writing.or(context, |context| Pin::new(stream).poll_shutdown(context))
    }
}

#[cfg(test)]
#[path = "serving_tests.rs"]
mod tests;
