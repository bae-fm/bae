//! The fill: fetches what a buffer's policy asks for from a source, until the
//! buffer stops or is dropped.

use super::*;
use crate::buffer_policy::FetchKind;
use futures_util::stream::{FuturesUnordered, StreamExt};
use std::sync::Weak;
use tracing::warn;

/// The filling of one buffer from one source at a time. A source whose fetch
/// fails ends ([`Self::from_source`]), and the fill's owner decides what
/// follows: another source goes on where that one ended, or the buffer fails
/// ([`Self::fail`]).
///
/// The fill keeps the buffer only weakly, so the buffer goes with its last
/// reader, and the wake it is told of that by.
pub struct BufferFill {
    buffer: Weak<SparseStreamingBuffer>,
    wake: Arc<Notify>,
    total: u64,
    /// Whether the last source ended with fetches that the buffer still
    /// expects.
    interrupted: bool,
}

impl BufferFill {
    /// The filling of `buffer`.
    pub fn new(buffer: &SharedSparseBuffer) -> Self {
        Self {
            buffer: Arc::downgrade(buffer),
            wake: buffer.fill_wake.clone(),
            total: buffer.get_total_size(),
            interrupted: false,
        }
    }

    /// Fetch what the policy asks for with `fetch` until the buffer stops or
    /// its last real user is dropped, one window (see `set_window`) at a time
    /// at most. The policy keeps one window behind each reader and eight ahead
    /// of it, and never drops the file's first window or the AVIO buffer past
    /// it. The fill starts every fetch the policy asks for, the readers' next
    /// window and the hinted ones together, and reports each landing.
    ///
    /// A failed fetch of a reader's bytes (or a short one, as
    /// `E::from(ShortRead)`) ends this source with that error: the call drops
    /// the fetches in flight and returns it, and the readers wait on. The next
    /// call asks its source for what the readers need by then, which a seek
    /// may have changed, and for the hinted chunks that never came. A failed
    /// hinted fetch is forgotten: the reader's own fetch asks for those bytes
    /// again.
    pub async fn from_source<F, Fut, E>(&mut self, fetch: F) -> Result<(), E>
    where
        F: Fn(u64, u64) -> Fut,
        Fut: std::future::Future<Output = Result<Vec<u8>, E>>,
        E: std::error::Error + From<ShortRead>,
    {
        if std::mem::take(&mut self.interrupted) {
            if let Some(buffer) = self.buffer.upgrade() {
                let mut inner = buffer.state();
                inner.pending.clear();
                buffer.step(&mut inner, Event::Interrupted);
            }
        }
        let mut running = FuturesUnordered::new();
        loop {
            let Some(buffer) = self.buffer.upgrade() else {
                debug!("buffer dropped, its fill ends");
                return Ok(());
            };
            if buffer.is_stopped() {
                debug!("buffer stopped, its fill ends");
                return Ok(());
            }

            #[cfg(any(test, feature = "test-instrumentation"))]
            let wakes_seen = buffer.fill_wakes.load(Ordering::SeqCst);
            let started = buffer.take_fetches();
            #[cfg(any(test, feature = "test-instrumentation"))]
            if started.is_empty() && running.is_empty() {
                buffer.fill_settled.send_replace(Some(wakes_seen));
            }
            drop(buffer);

            for run in started {
                let range = byte_range(run.chunks.clone(), self.total);
                let offset = range.start;
                let len = range.end - offset;
                let fetching = fetch(offset, len);
                running.push(async move { (run, offset, len, fetching.await) });
            }

            let landed = tokio::select! {
                () = self.wake.notified() => continue,
                Some(landed) = running.next(), if !running.is_empty() => landed,
            };
            let (run, offset, len, fetched) = landed;
            let fetched = match fetched {
                Ok(data) if data.len() == len as usize => Ok(data),
                Ok(data) => {
                    Err(E::from(ShortRead { offset, requested: len, received: data.len() as u64 }))
                }
                Err(error) => Err(error),
            };
            let Some(buffer) = self.buffer.upgrade() else {
                debug!("buffer dropped during a fetch, discarding {len} bytes at {offset}");
                return Ok(());
            };
            match fetched {
                Ok(data) => buffer.land(run.chunks, Bytes::from(data)),
                Err(error) if run.kind == FetchKind::Hint => {
                    let mut inner = buffer.state();
                    if inner.stop.is_none() {
                        warn!(buffer = buffer.id, offset, len, %error, "a hinted audio fetch failed");
                        buffer.step(&mut inner, Event::FetchFailed { run: run.chunks });
                    }
                }
                Err(error) => {
                    self.interrupted = true;
                    return Err(error);
                }
            }
        }
    }

    /// Wait until the buffer has stopped or its last real user is gone, while
    /// no source fills it.
    pub async fn stopped(&self) {
        while self.buffer.upgrade().is_some_and(|buffer| !buffer.is_stopped()) {
            self.wake.notified().await;
        }
    }

    /// Fail the buffer with `error`, which unblocks every reader with it, and
    /// return it for the owner to report. A failure on a buffer already
    /// stopped or dropped belongs to a track that has left, so it returns
    /// `Ok` and nothing reports it.
    pub fn fail<E>(&self, error: E) -> Result<(), Arc<E>>
    where
        E: std::error::Error + Send + Sync + 'static,
    {
        let error = Arc::new(error);
        match self.buffer.upgrade() {
            Some(buffer) if buffer.fail(SourceReadError::new(error.clone())) => Err(error),
            _ => {
                debug!("a read failed on a stopped or dropped buffer: {error}");
                Ok(())
            }
        }
    }
}

impl SparseStreamingBuffer {
    /// Fill the buffer from one source, whose first failed fetch of a reader's
    /// bytes fails the buffer (see [`BufferFill`]).
    pub async fn fill_on_demand<F, Fut, E>(self: Arc<Self>, fetch: F) -> Result<(), Arc<E>>
    where
        F: Fn(u64, u64) -> Fut,
        Fut: std::future::Future<Output = Result<Vec<u8>, E>>,
        E: std::error::Error + From<ShortRead> + Send + Sync + 'static,
    {
        let mut fill = BufferFill::new(&self);
        drop(self);
        match fill.from_source(fetch).await {
            Ok(()) => Ok(()),
            Err(error) => fill.fail(error),
        }
    }
}

#[cfg(test)]
#[path = "fill_tests.rs"]
mod tests;
