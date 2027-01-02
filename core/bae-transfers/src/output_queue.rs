//! The export and save queue's owner: its table, the task running its active
//! entry, and how far that entry has got. The table is the queue: what is
//! queued, active or failed, in order, and whether the queue is paused. The
//! task and its progress live here, since neither outlives the process.

pub mod tables;

use crate::output_snapshot::{OutputEntry, OutputPhaseSnapshot};
use crate::transfers::TransferError;
use bae_diagnostics::UiError;
use bae_store::{DbError, Store, WriteContext};
use bae_util::task_failure::{caught, caught_sync, Bug, TaskFailed};
use std::future::Future;
use std::sync::{Arc, Mutex};
use tokio::sync::Notify;
use tracing::{debug, error};

/// The work of an entry, as a panic in it names it.
const EXPORT: &str = "export a release";

/// A queued operation that has been started: the handle a cancel aborts, and the
/// future that yields the operation's outcome.
pub struct RunningOp<Fut> {
    abort: tokio::task::AbortHandle,
    outcome: Fut,
}

impl<Fut> RunningOp<Fut> {
    pub fn new(abort: tokio::task::AbortHandle, outcome: Fut) -> Self {
        Self { abort, outcome }
    }

    /// The same operation with its outcome handed to `then`, whose future
    /// awaits it as part of the outcome it makes.
    pub fn then<Next>(self, then: impl FnOnce(Fut) -> Next) -> RunningOp<Next> {
        RunningOp { abort: self.abort, outcome: then(self.outcome) }
    }
}

/// The entry a worker's operation is running, which only the operation's own
/// write can end. A successful operation hands back the [`Finished`] that
/// [`ActiveEntry::finish_on`] returns, so its work and its entry's end commit
/// in one write or not at all.
pub struct ActiveEntry {
    release_id: String,
}

impl ActiveEntry {
    fn new(release_id: &str) -> Self {
        Self { release_id: release_id.to_string() }
    }

    /// End the entry in `sql`, the write that also commits the operation's
    /// work: it leaves the queue. Fails the write, rolling the work back
    /// with it, with [`DbError::EntryCancelled`] when the entry had already
    /// left, cancelled while it ran.
    pub fn finish_on(&self, sql: &WriteContext<'_>) -> Result<Finished, DbError> {
        if tables::finish_on(sql, &self.release_id)? {
            Ok(Finished(()))
        } else {
            Err(DbError::EntryCancelled { release_id: self.release_id.clone() })
        }
    }
}

/// That an operation ended its entry: only [`ActiveEntry::finish_on`] makes
/// one.
#[derive(Debug)]
pub struct Finished(());

/// The task running the active entry. It is registered before the entry
/// starts in the table and dropped only after the entry has left `active`
/// there, so an entry the table reads as active always has one, with its
/// percent.
struct Running {
    release_id: String,
    abort: tokio::task::AbortHandle,
    percent: u8,
}

struct Shared {
    /// Wakes the worker parked on an empty or paused queue.
    wake: Notify,
    running: Mutex<Option<Running>>,
    /// The active entry's percent, by release, once it has started.
    transfers: crate::ReleaseTransfers<u8>,
    /// How often the worker found nothing to start and parked, for a test that
    /// waits for it.
    #[cfg(test)]
    parks: tokio::sync::watch::Sender<u64>,
}

/// The export and save queue. Clones share its worker.
#[derive(Clone)]
pub struct Outputs {
    store: Store,
    shared: Arc<Shared>,
}

#[cfg(test)]
impl Outputs {
    /// Wait until the worker has found nothing to start and parked, `count`
    /// times in all.
    pub(crate) async fn parked(&self, count: u64) {
        self.shared
            .parks
            .subscribe()
            .wait_for(|parks| *parks >= count)
            .await
            .expect("the queue's sender lives as long as the queue");
    }
}

impl Outputs {
    pub fn new(store: Store) -> Self {
        Self {
            store,
            shared: Arc::new(Shared {
                wake: Notify::new(),
                running: Mutex::new(None),
                transfers: crate::ReleaseTransfers::new(),
                #[cfg(test)]
                parks: tokio::sync::watch::channel(0).0,
            }),
        }
    }

    /// Queue `entry`, unless its release is queued already or the library no
    /// longer has it, and wake the worker if it went in.
    pub async fn enqueue(&self, entry: OutputEntry) -> Result<tables::EntryQueued, DbError> {
        let queued = self.store.call(move |sql| tables::enqueue_on(sql, &entry)).await?;
        if queued == tables::EntryQueued::Added {
            self.wake();
        }
        Ok(queued)
    }

    /// Wake the worker parked on an empty or paused queue.
    fn wake(&self) {
        self.shared.wake.notify_one();
    }

    /// Pause or resume. Pausing stops the running task at once, as a cancel
    /// does, but leaves its entry queued; while paused the worker parks
    /// instead of starting the next release. Resuming wakes the worker, which
    /// runs the stopped entry again from its start.
    pub async fn set_paused(&self, paused: bool) -> Result<(), DbError> {
        let was_paused = self.store.call(move |sql| tables::set_paused_on(sql, paused)).await?;
        if paused {
            self.stop(|_| true);
        } else if was_paused {
            self.wake();
        }
        Ok(())
    }

    /// Take out a queued or failed entry; abort the active one's task.
    pub async fn cancel(&self, release_id: &str) -> Result<(), DbError> {
        let cancelled = release_id.to_string();
        self.store.call(move |sql| tables::cancel_on(sql, &cancelled)).await?;
        self.stop(|running| running == release_id);
        Ok(())
    }

    /// Abort the running task when `cancelled` names its release, whose entry
    /// the table no longer holds as active, and take its transfer off the
    /// list of transfers in progress.
    fn stop(&self, cancelled: impl Fn(&str) -> bool) {
        let mut running = self.shared.running.lock().unwrap();
        let Some(stopped) = running.take_if(|running| cancelled(&running.release_id)) else {
            return;
        };
        stopped.abort.abort();
        self.shared.transfers.remove(&stopped.release_id);
    }

    /// Record the active entry's percent. For a release that no task runs,
    /// nothing changes.
    pub(crate) fn set_active_percent(&self, release_id: &str, percent: u8) {
        let mut running = self.shared.running.lock().unwrap();
        let Some(running) = running.as_mut().filter(|running| running.release_id == release_id)
        else {
            tracing::warn!(
                release_id,
                percent,
                "ignored active queue percent for a release no task runs"
            );
            return;
        };
        running.percent = percent;
        // Not started in the table yet, the release is unlisted: the start
        // publishes it.
        self.shared.transfers.advance(release_id, percent);
    }

    /// The running entry's percent, by release: an entry for every release
    /// a read of the table made before this one saw as active.
    pub(crate) fn active_percents(&self) -> std::collections::BTreeMap<String, u8> {
        self.shared
            .running
            .lock()
            .unwrap()
            .iter()
            .map(|running| (running.release_id.clone(), running.percent))
            .collect()
    }

    /// Hear the active entry's percent, by release, and each change to it.
    pub fn watch_transfers(&self) -> crate::ReleaseTransfersWatch<u8> {
        self.shared.transfers.watch()
    }

    /// Every entry of the queue now.
    pub async fn snapshot(&self) -> Result<OutputPhaseSnapshot, DbError> {
        self.store.read(|sql| crate::output_rows::output_queue_on(&sql)).await
    }

    /// Follow every entry of the queue, for a test that waits on the whole
    /// queue.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn subscribe(&self) -> coven::LiveQuery<OutputPhaseSnapshot, DbError> {
        crate::output_rows::subscribe_output_queue(&self.store)
    }

    fn register(&self, release_id: &str, abort: tokio::task::AbortHandle) {
        *self.shared.running.lock().unwrap() =
            Some(Running { release_id: release_id.to_string(), abort, percent: 0 });
    }

    /// Publish the running entry's percent once the table has it active,
    /// unless a cancel stopped it meanwhile.
    fn publish_started(&self, release_id: &str) {
        let running = self.shared.running.lock().unwrap();
        let Some(running) = running.as_ref().filter(|running| running.release_id == release_id)
        else {
            return;
        };
        self.shared.transfers.set(release_id, running.percent);
    }

    /// Drop the running entry's task once the table no longer has it active.
    fn unregister(&self, release_id: &str) {
        let mut running = self.shared.running.lock().unwrap();
        if running.as_ref().is_some_and(|running| running.release_id == release_id) {
            *running = None;
        }
        self.shared.transfers.remove(release_id);
    }

    /// Drain the queue serially, one release at a time, forever. The caller
    /// supplies only `start`, which spawns the release's work and hands back its
    /// abort handle and the future that yields its outcome, the hook that reports the outcome to diagnostics (`on_done`),
    /// the one that reports a failed write of the queue's own table
    /// (`store_failed`), after which the worker waits to be woken again, and
    /// the one that hands on a panic's bug (`bug`).
    ///
    /// The protocol:
    ///
    /// - A cancel can land in the gap between picking a release and starting it.
    ///   The task is registered before the table marks the entry active, and a
    ///   cancel takes the entry out of the table before it aborts the registered
    ///   task: either the table refuses the start, and the work just started is
    ///   aborted and dropped, or the cancel finds the task and aborts it.
    /// - A cancel during the work takes the entry out and aborts the task, so
    ///   the table refusing the finish or the failure is what tells a cancel
    ///   from either. A cancelled release is neither re-added nor marked failed.
    /// - A pause during the work puts the entry back to queued and aborts the
    ///   task, so the table refusing the failure tells a pause from a failure;
    ///   the entry stays queued for the resume. A pause landing between the
    ///   pick and the start makes the table refuse the start, and the work
    ///   just started is aborted the same way.
    /// - Success takes the entry out, in the operation's own write: it ends
    ///   its entry with [`ActiveEntry::finish_on`] beside its work, so both
    ///   commit together, and a cancel that took the entry out meanwhile
    ///   fails that write ([`DbError::EntryCancelled`]) and rolls the work
    ///   back. Failure marks the entry failed, and it stays until the person
    ///   cancels it.
    /// - An entry whose work or `on_done` panics hands its bug to
    ///   `bug` and fails as any failure does; the worker goes on to the next
    ///   entry.
    pub async fn run_serial<Start, Fut, Done, StoreFailed, ReportBug>(
        &self,
        mut start: Start,
        mut on_done: Done,
        store_failed: StoreFailed,
        bug: ReportBug,
    ) where
        Start: FnMut(OutputEntry, ActiveEntry) -> RunningOp<Fut>,
        Fut: Future<Output = Result<Finished, TransferError>>,
        Done: FnMut(&str, Result<(), &TransferError>),
        StoreFailed: Fn(&DbError),
        ReportBug: Fn(Bug) -> Bug,
    {
        let failed = |panic: Bug| -> TransferError { TaskFailed::Panicked(bug(panic)).into() };
        let mut done = |release_id: &str, result: Result<(), &TransferError>| {
            if let Err(panic) = caught_sync(EXPORT, || on_done(release_id, result)) {
                bug(panic);
            }
        };
        let store = &self.store;
        loop {
            let entry = match store.read(|sql| crate::output_rows::next_output_on(&sql)).await {
                Ok(Some(entry)) => entry,
                Ok(None) => {
                    #[cfg(test)]
                    self.shared.parks.send_modify(|parks| *parks += 1);
                    self.shared.wake.notified().await;
                    continue;
                }
                Err(error) => {
                    store_failed(&error);
                    self.shared.wake.notified().await;
                    continue;
                }
            };
            let release_id = entry.release_id.clone();
            let active = ActiveEntry::new(&release_id);

            let RunningOp { abort, outcome } = start(entry, active);

            self.register(&release_id, abort.clone());
            let activated = release_id.clone();
            match store.call(move |sql| tables::activate_on(sql, &activated)).await {
                Ok(true) => self.publish_started(&release_id),
                Ok(false) => {
                    self.unregister(&release_id);
                    abort.abort();
                    debug!("export of {release_id} cancelled before it started; aborting");
                    continue;
                }
                Err(store) => {
                    self.unregister(&release_id);
                    abort.abort();
                    store_failed(&store);
                    self.shared.wake.notified().await;
                    continue;
                }
            }

            let result = caught(EXPORT, outcome).await.unwrap_or_else(|panic| Err(failed(panic)));
            let ended = match &result {
                // The operation's own write ended the entry.
                Ok(Finished(())) => Ok(true),
                Err(error) => {
                    let failure = UiError::of(error.category(), error);
                    let ended_id = release_id.clone();
                    store.call(move |sql| tables::fail_on(sql, &ended_id, &failure)).await
                }
            };
            self.unregister(&release_id);
            match ended {
                Ok(true) => {
                    if let Err(error) = &result {
                        error!("export of {release_id} failed: {error}");
                    }
                    done(&release_id, result.as_ref().map(|_| ()));
                }
                Ok(false) => {
                    debug!("export of {release_id} ended after cancel; leaving queue as-is")
                }
                Err(store) => {
                    store_failed(&store);
                    self.shared.wake.notified().await;
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "output_queue_tests.rs"]
mod tests;
