//! The waits of a buffer's readers for bytes that aren't here.

use super::SparseStreamingBuffer;
use tokio::sync::watch;

/// Where a buffer's readers stand.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Standing {
    /// How many reads wait for bytes.
    waiting: usize,
    /// How many times a read that waited got bytes.
    served: u64,
}

impl SparseStreamingBuffer {
    /// A read waits for bytes until the returned value is dropped.
    pub(super) fn begin_read_wait(&self) -> ReadWait<'_> {
        self.read_waits.send_modify(|standing| standing.waiting += 1);
        ReadWait(&self.read_waits)
    }

    /// A read got bytes, whether it waited for them or not.
    pub(super) fn read_served(&self) {
        self.read_waits.send_if_modified(|standing| {
            let some_wait = standing.waiting > 0;
            standing.served += u64::from(some_wait);
            some_wait
        });
    }

    /// Follow the readers' waits for bytes that aren't here.
    pub fn subscribe_waits(&self) -> ReaderWaits {
        ReaderWaits { rx: self.read_waits.subscribe(), served: 0 }
    }
}

/// One read that waits.
pub(super) struct ReadWait<'a>(&'a watch::Sender<Standing>);

impl Drop for ReadWait<'_> {
    fn drop(&mut self) {
        self.0.send_modify(|standing| standing.waiting -= 1);
    }
}

/// Follows the waits of one buffer's readers for bytes that aren't here.
pub struct ReaderWaits {
    rx: watch::Receiver<Standing>,
    /// What had been served as the wait followed now began.
    served: u64,
}

impl ReaderWaits {
    /// Return once a reader waits for bytes. Never returns once the buffer is
    /// gone.
    pub async fn begun(&mut self) {
        match self.rx.wait_for(|standing| standing.waiting > 0).await.map(|now| now.served) {
            Ok(served) => self.served = served,
            Err(_) => std::future::pending().await,
        }
    }

    /// Return once the wait that [`Self::begun`] found is over: a reader got
    /// bytes since, or none waits. Never returns once the buffer is gone.
    pub async fn over(&mut self) {
        let served = self.served;
        let over = |standing: &Standing| standing.waiting == 0 || standing.served != served;
        if self.rx.wait_for(over).await.is_err() {
            std::future::pending().await
        }
    }
}

#[cfg(test)]
#[path = "reader_waits_tests.rs"]
mod tests;
