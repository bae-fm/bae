//! The lock that orders writes to candidates' folder state.
//!
//! A write that gates on a candidate's entry and standing reads them inside
//! its own transaction, so the gate needs no lock. A writer takes this lock
//! for what its transaction does not cover:
//!
//! - A pane control that changes a preparation, an identification storing its
//!   verdict and an import claiming its candidate compose what they write, or
//!   what they import, from rows read before the transaction. Under the lock,
//!   each of them reads what the one before it wrote.
//! - A file decision is also ordered against scans: a scan checks the stored
//!   file decisions' revisions under the lock before it stores what it read.
//! - Scans, adding and removing watched folders, and combining releases and
//!   separating picked ones announce what they stored, and holding the lock
//!   keeps those announcements in the order of the writes.
//!
//! Picking an album, changing the lookup choices, setting a release aside and
//! storing a pane's failure compose nothing from a read before their
//! transaction and don't take it.
//!
//! How long one holder keeps the lock is how long every other one waits.
//! Each holder names what it is doing; releasing the lock logs how long that
//! operation waited for it and held it, and warns when a hold was long enough
//! for a click queued behind it to be felt.

use std::sync::Arc;
use std::time::Duration;
// Tokio's clock, so a test can hold the lock for a given time without waiting it.
use tokio::time::Instant;

/// A hold at least this long is a click queued behind it that the person
/// notices, and is logged as a warning naming the operation that held it.
const NOTICEABLE_HOLD: Duration = Duration::from_millis(250);

/// The folder-state commit lock. Clones share the one lock.
#[derive(Clone)]
pub(crate) struct FolderStateCommit {
    lock: Arc<tokio::sync::Mutex<()>>,
    #[cfg(test)]
    waiting: Arc<Waiting>,
}

/// How many callers are queued for the lock, for a test to wait on.
#[cfg(test)]
#[derive(Default)]
struct Waiting {
    count: std::sync::atomic::AtomicUsize,
    arrived: tokio::sync::Notify,
}

impl FolderStateCommit {
    pub(crate) fn new() -> Self {
        Self {
            lock: Arc::new(tokio::sync::Mutex::new(())),
            #[cfg(test)]
            waiting: Arc::default(),
        }
    }

    /// Wait for the lock and hold it for `operation`, which names the holder
    /// in the log lines its release writes.
    pub(crate) async fn lock(&self, operation: &'static str) -> FolderStateCommitGuard {
        let asked = Instant::now();
        let ask = self.lock.clone().lock_owned();
        #[cfg(test)]
        let ask = self.waiting.count_while_queued(ask);
        let guard = ask.await;
        let acquired = Instant::now();
        FolderStateCommitGuard { _guard: guard, operation, waited: acquired - asked, acquired }
    }
}

#[cfg(test)]
impl Waiting {
    /// Drive `ask`, a caller's ask for the lock, and count the caller from
    /// the poll that queued it until it gets the lock or is dropped.
    async fn count_while_queued<F: std::future::Future>(&self, ask: F) -> F::Output {
        let mut ask = std::pin::pin!(ask);
        // tokio's mutex queues a caller at a poll with cooperative budget
        // left. Without the budget limit, pending means queued.
        let first_poll = tokio::task::unconstrained(std::future::poll_fn(|cx| {
            std::task::Poll::Ready(ask.as_mut().poll(cx))
        }))
        .await;
        match first_poll {
            std::task::Poll::Ready(output) => output,
            std::task::Poll::Pending => {
                let _queued = Queued::count(self);
                ask.await
            }
        }
    }
}

/// One queued caller in the count, until this is dropped.
#[cfg(test)]
struct Queued<'a>(&'a Waiting);

#[cfg(test)]
impl<'a> Queued<'a> {
    fn count(waiting: &'a Waiting) -> Self {
        waiting.count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        waiting.arrived.notify_waiters();
        Self(waiting)
    }
}

#[cfg(test)]
impl Drop for Queued<'_> {
    fn drop(&mut self) {
        self.0.count.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    }
}

#[cfg(test)]
impl FolderStateCommit {
    /// Wait until `count` callers are queued for the lock.
    pub(crate) async fn waiting_reaches(&self, count: usize) {
        loop {
            let arrived = self.waiting.arrived.notified();
            tokio::pin!(arrived);
            arrived.as_mut().enable();
            if self.waiting.count.load(std::sync::atomic::Ordering::SeqCst) >= count {
                return;
            }
            arrived.await;
        }
    }
}

/// The lock, held for one operation until this is dropped.
pub(crate) struct FolderStateCommitGuard {
    _guard: tokio::sync::OwnedMutexGuard<()>,
    operation: &'static str,
    waited: Duration,
    acquired: Instant,
}

impl Drop for FolderStateCommitGuard {
    fn drop(&mut self) {
        let held = self.acquired.elapsed();
        let waited_ms = self.waited.as_millis() as u64;
        let held_ms = held.as_millis() as u64;
        if held >= NOTICEABLE_HOLD {
            tracing::warn!(
                operation = self.operation,
                waited_ms,
                held_ms,
                "folder-state commit lock held long enough to delay what waits on it"
            );
        } else {
            tracing::debug!(
                operation = self.operation,
                waited_ms,
                held_ms,
                "folder-state commit lock released"
            );
        }
    }
}

#[cfg(test)]
#[path = "folder_state_commit_tests.rs"]
mod tests;
