//! A serial release queue's owner: its table, the task running its active
//! entry, and how far that entry has got. The table is the queue: what is
//! queued, active or failed, in order, and whether the queue is paused. The
//! task and its progress live here, since neither outlives the process.

mod computer;
mod originals;
pub mod rows;
pub mod tables;
mod writes;

use crate::download_snapshot::DownloadRequest;
use crate::release_queue::ReleaseQueueEntry;
#[cfg(any(desktop, test, feature = "test-utils"))]
use crate::release_queue::ReleaseQueueSnapshot;
use crate::transfers::TransferError;
use bae_diagnostics::UiError;
use bae_store::DbError;
use bae_store::Store;
use bae_store::WriteContext;
use bae_util::task_failure::{caught, caught_sync, Bug, TaskFailed};
use rows::NextUp;
use std::future::Future;
use std::marker::PhantomData;
use std::sync::{Arc, Mutex};
use tables::QueuedPayload;
use tokio::sync::Notify;
use tracing::{debug, error, info};

/// A queued operation that has been started: the handle a cancel aborts, and the
/// future that yields the operation's outcome.
pub struct RunningOp<Fut> {
    abort: tokio::task::AbortHandle,
    outcome: Fut,
}

/// A running operation whose outcome is boxed, as [`RunningOp::boxed`] makes
/// it.
pub type BoxedOp<T> = RunningOp<std::pin::Pin<Box<dyn Future<Output = T> + Send>>>;

impl<Fut> RunningOp<Fut> {
    pub fn new(abort: tokio::task::AbortHandle, outcome: Fut) -> Self {
        Self { abort, outcome }
    }

    /// The same operation with its outcome boxed, for a worker whose entries
    /// run different futures.
    pub fn boxed(self) -> BoxedOp<Fut::Output>
    where
        Fut: Future + Send + 'static,
    {
        RunningOp { abort: self.abort, outcome: Box::pin(self.outcome) }
    }

    /// The same operation with its outcome handed to `then`, whose future
    /// awaits it as part of the outcome it makes.
    pub fn then<Next>(self, then: impl FnOnce(Fut) -> Next) -> RunningOp<Next> {
        RunningOp { abort: self.abort, outcome: then(self.outcome) }
    }

    #[cfg(any(test, feature = "test-utils"))]
    pub async fn finish(self) -> Fut::Output
    where
        Fut: Future,
    {
        self.outcome.await
    }
}

/// The entry a worker's operation is running, which only the operation's own
/// write can end. A successful operation hands back the [`Finished`] that
/// [`ActiveEntry::finish_on`] returns, so its work and its entry's end commit
/// in one write or not at all.
pub struct ActiveEntry<Extra> {
    release_id: String,
    _queue: PhantomData<fn() -> Extra>,
}

impl<Extra: QueuedPayload> ActiveEntry<Extra> {
    pub(crate) fn new(release_id: &str) -> Self {
        Self { release_id: release_id.to_string(), _queue: PhantomData }
    }

    /// End the entry in `sql`, the write that also commits the operation's
    /// work: it leaves the queue. Fails the write, rolling the work back
    /// with it, with [`DbError::EntryCancelled`] when the entry had already
    /// left, cancelled while it ran.
    pub fn finish_on(&self, sql: &WriteContext<'_>) -> Result<Finished, DbError> {
        if tables::finish_queued_release_on::<Extra>(sql, &self.release_id)? {
            Ok(Finished(()))
        } else {
            Err(DbError::EntryCancelled { release_id: self.release_id.clone() })
        }
    }
}

/// How an entry whose work ended left `active`.
enum Left {
    /// It finished, or failed and stays listed.
    Ended,
    /// It waits for an original of its release's files.
    Waits,
    /// A cancel or a pause took it from the work before the work ended.
    Cancelled,
}

/// That an operation ended its entry: only [`ActiveEntry::finish_on`] makes
/// one.
#[derive(Debug)]
pub struct Finished(());

/// Resolves once coven's word on the way to the library's storage differs from
/// `seen`, the value the worker's last read of the queue held it back by. A
/// fresh subscription's first result is the value now, so a change that
/// happened since that read counts, which one subscription kept across reads
/// would miss: its results skip a change that has changed back, while the read
/// saw the way in between. A failed read answers too: the worker's own read
/// reports it. Never once the store has closed.
async fn way_changed_from(store: &Store, seen: bae_store::network::StorageInReach) {
    let mut way = store.results(bae_store::network::subscribe_storage_in_reach(store));
    match way.next().await {
        Some(Ok(now)) if now == seen => {}
        Some(_) => return,
        None => return std::future::pending().await,
    }
    if way.next().await.is_none() {
        std::future::pending::<()>().await;
    }
}

/// The task running the active entry. It is registered before the entry
/// starts in the table and dropped only after the entry has left `active`
/// there, so an entry the table reads as active always has one, with its
/// progress.
struct Running<Progress> {
    release_id: String,
    abort: tokio::task::AbortHandle,
    progress: Progress,
}

struct Shared<Progress> {
    /// Wakes the worker parked on an empty or paused queue.
    wake: Notify,
    running: Mutex<Option<Running<Progress>>>,
    /// The active entry's progress, by release, once it has started.
    transfers: crate::ReleaseTransfers<Progress>,
    /// What a test waits on: how often the worker found nothing to start and
    /// parked, and how many wakes it had been sent when it last read the
    /// queue.
    #[cfg(any(test, feature = "test-utils"))]
    rest: tokio::sync::watch::Sender<Rest>,
    /// How many wakes have been sent.
    #[cfg(any(test, feature = "test-utils"))]
    wakes_sent: std::sync::atomic::AtomicU64,
}

/// How the worker last came to rest, for a test.
#[cfg(any(test, feature = "test-utils"))]
#[derive(Clone, Copy, Default)]
struct Rest {
    parks: u64,
    /// The wakes sent before the read that found nothing to start.
    wakes_heard: u64,
}

pub struct QueuedReleases<Extra, Progress> {
    store: Store,
    shared: Arc<Shared<Progress>>,
    _extra: PhantomData<fn() -> Extra>,
}

impl<Extra, Progress> Clone for QueuedReleases<Extra, Progress> {
    fn clone(&self) -> Self {
        Self { store: self.store.clone(), shared: self.shared.clone(), _extra: PhantomData }
    }
}

#[cfg(any(test, feature = "test-utils"))]
impl<Extra, Progress> QueuedReleases<Extra, Progress> {
    /// Wait until the worker has found nothing to start and parked, `count`
    /// times in all.
    #[cfg(test)]
    pub(crate) async fn parked(&self, count: u64) {
        self.shared
            .rest
            .subscribe()
            .wait_for(|rest| rest.parks >= count)
            .await
            .expect("the queue's sender lives as long as the queue");
    }

    /// Wait until the worker has read the queue as the last wake sent left
    /// it and found nothing to start. A test that moves entries without the
    /// worker waits for this first: a wake the worker has yet to hear would
    /// have it read the entries as the test left them, and take them.
    pub async fn settled(&self) {
        self.shared
            .rest
            .subscribe()
            .wait_for(|rest| {
                rest.wakes_heard == self.shared.wakes_sent.load(std::sync::atomic::Ordering::SeqCst)
            })
            .await
            .expect("the queue's sender lives as long as the queue");
    }
}

impl<Extra, Progress> QueuedReleases<Extra, Progress>
where
    Extra: QueuedPayload,
    Progress: Clone + PartialEq + Send + Sync + 'static,
{
    pub fn new(store: Store) -> Self {
        Self {
            store,
            shared: Arc::new(Shared {
                wake: Notify::new(),
                running: Mutex::new(None),
                transfers: crate::ReleaseTransfers::new(),
                #[cfg(any(test, feature = "test-utils"))]
                rest: tokio::sync::watch::channel(Rest::default()).0,
                #[cfg(any(test, feature = "test-utils"))]
                wakes_sent: std::sync::atomic::AtomicU64::new(0),
            }),
            _extra: PhantomData,
        }
    }

    /// Queue every entry in order, in one write that passes over a release
    /// already queued and names each one the library no longer holds, and
    /// wake the worker if any went in.
    #[cfg(desktop)]
    pub async fn enqueue_all(
        &self,
        entries: Vec<ReleaseQueueEntry<Extra>>,
    ) -> Result<tables::ReleasesQueued, DbError> {
        let queued =
            self.store.call(move |sql| tables::enqueue_held_releases_on(sql, entries)).await?;
        if queued.added {
            self.wake();
        }
        Ok(queued)
    }

    /// Wake the worker parked on an empty or paused queue.
    fn wake(&self) {
        #[cfg(any(test, feature = "test-utils"))]
        self.shared.wakes_sent.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.shared.wake.notify_one();
    }

    /// Wake the worker after entries went into its queue elsewhere.
    pub fn queued(&self) {
        self.wake();
    }

    /// Pause or resume. Pausing stops the running task at once, as a cancel
    /// does, but leaves its entry queued; while paused the worker parks
    /// instead of starting the next release. Resuming wakes the worker, which
    /// runs the stopped entry again: a pin continues from the bytes it kept,
    /// and a move to this device, an export or a save starts from its start.
    pub async fn set_paused(&self, paused: bool) -> Result<(), DbError> {
        let was_paused = self
            .store
            .call(move |sql| tables::set_release_queue_paused_on::<Extra>(sql, paused))
            .await?;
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
        self.store
            .call(move |sql| tables::cancel_queued_release_on::<Extra>(sql, &cancelled))
            .await?;
        self.stop(|running| running == release_id);
        Ok(())
    }

    /// Have the worker try each entry that waits for an original again, in its
    /// place.
    pub async fn try_waiting(&self) -> Result<(), DbError> {
        if self.store.call(|sql| Extra::try_waiting_on(sql)).await? {
            self.wake();
        }
        Ok(())
    }

    /// Queue every entry that failed or waits for an original again and wake
    /// the worker.
    pub async fn retry_failed(&self) -> Result<(), DbError> {
        if self.store.call(|sql| tables::retry_failed_releases_on::<Extra>(sql)).await? {
            self.wake();
        }
        Ok(())
    }

    /// Queue `release_id`'s entry again, which failed or waits for an original,
    /// and wake the worker; any other entry is left as it is.
    pub async fn retry_failed_release(&self, release_id: &str) -> Result<(), DbError> {
        let retried = release_id.to_string();
        if self
            .store
            .call(move |sql| tables::retry_failed_release_on::<Extra>(sql, &retried))
            .await?
        {
            self.wake();
        }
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

    /// Record the active entry's progress. `false` when no task runs that
    /// release, in which case nothing changes.
    pub fn set_active_progress(&self, release_id: &str, progress: Progress) -> bool {
        let mut running = self.shared.running.lock().unwrap();
        let Some(running) = running.as_mut().filter(|running| running.release_id == release_id)
        else {
            return false;
        };
        running.progress = progress.clone();
        // Not started in the table yet, the release is unlisted: the start
        // publishes it.
        self.shared.transfers.advance(release_id, progress);
        true
    }

    /// The running entry's progress, by release: an entry for every release
    /// a read of the table made before this one saw as active.
    #[cfg(any(desktop, test))]
    pub fn active_progress(&self) -> std::collections::BTreeMap<String, Progress> {
        self.shared
            .running
            .lock()
            .unwrap()
            .iter()
            .map(|running| (running.release_id.clone(), running.progress.clone()))
            .collect()
    }

    /// Hear the active entry's progress, by release, and each change to it.
    pub fn watch_transfers(&self) -> crate::ReleaseTransfersWatch<Progress> {
        self.shared.transfers.watch()
    }

    /// Every entry of the queue now.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn snapshot(&self) -> Result<ReleaseQueueSnapshot<Extra, ()>, DbError> {
        self.store.read(|sql| tables::release_queue_on::<Extra>(&sql)).await
    }

    /// Follow every entry of the queue, for a test that waits on the whole
    /// queue.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn subscribe(
        &self,
    ) -> coven::LiveQuery<ReleaseQueueSnapshot<Extra, ()>, bae_store::DbError> {
        Extra::subscribe_queue(&self.store)
    }

    fn register(&self, release_id: &str, abort: tokio::task::AbortHandle, progress: Progress) {
        *self.shared.running.lock().unwrap() =
            Some(Running { release_id: release_id.to_string(), abort, progress });
    }

    /// Publish the running entry's progress once the table has it active,
    /// unless a cancel stopped it meanwhile.
    fn publish_started(&self, release_id: &str) {
        let running = self.shared.running.lock().unwrap();
        let Some(running) = running.as_ref().filter(|running| running.release_id == release_id)
        else {
            return;
        };
        self.shared.transfers.set(release_id, running.progress.clone());
    }

    /// Start `release_id`'s entry with `abort` as its task, as the worker
    /// does — for a test that drives progress without a worker. An entry
    /// starts only on a running queue, so the queue is resumed in the same
    /// write, and no worker is woken: one parked on the paused queue stays
    /// parked, leaving the entry to the test, until the network changes. A
    /// test that changes the network has the worker run the entry instead.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn activate_for_test(
        &self,
        release_id: &str,
        abort: tokio::task::AbortHandle,
        progress: Progress,
    ) -> Result<bool, DbError> {
        self.register(release_id, abort, progress);
        let activated = release_id.to_string();
        let started = self
            .store
            .call(move |sql| {
                tables::set_release_queue_paused_on::<Extra>(sql, false)?;
                tables::activate_queued_release_on::<Extra>(sql, &activated)
            })
            .await?;
        if started {
            self.publish_started(release_id);
        } else {
            self.unregister(release_id);
        }
        Ok(started)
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
    /// supplies only `start` — resolve the release's initial progress, spawn its
    /// work, and hand back the abort handle plus the future that yields its
    /// outcome — the hook that reports the outcome to diagnostics (`on_done`),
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
    /// - A move-to-this-device can take a picked pin's place in that gap. The
    ///   table refuses to start work the entry no longer names, and the next
    ///   pick takes the entry as it then reads.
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
    ///   back. Failure marks the entry failed and leaves it for retry. A `start` that fails marks it failed the same way — nothing was
    ///   spawned.
    /// - Work that got no answer from the computer that keeps the library puts
    ///   the entry back in its place, in a queue that waits for the
    ///   computer. The worker first has coven find out whether the computer
    ///   answers. When it doesn't, the next look finds the queue held. When it
    ///   does, and while sync is stopped, the worker tries the entry again
    ///   after a wait that grows with each try.
    /// - A pin that fails because the computer that keeps the library can't
    ///   read one of the release's originals waits for the original, and the
    ///   worker goes on to the next entry. The worker takes it again, in its
    ///   place, as the library opens, when the app comes to the front, once the
    ///   way to storage changes, and after waits that grow. An original that is
    ///   as it was leaves the entry waiting.
    ///   An entry tried again that finds this device not connected to storage
    ///   waits on with its reason, and the worker tries it again as it does work
    ///   that lost the computer.
    /// - An entry whose `start`, work or `on_done` panics hands its bug to
    ///   `bug` and fails as any failure does; the worker goes on to the next
    ///   entry.
    pub async fn run_serial<Start, StartFut, Fut, Done, StoreFailed, ReportBug>(
        &self,
        label: &'static str,
        mut start: Start,
        mut on_done: Done,
        store_failed: StoreFailed,
        bug: ReportBug,
    ) where
        Start: FnMut(ReleaseQueueEntry<Extra>, ActiveEntry<Extra>) -> StartFut,
        StartFut: Future<Output = Result<(Progress, RunningOp<Fut>), TransferError>>,
        Fut: Future<Output = Result<Finished, TransferError>>,
        Done: FnMut(&str, Result<(), &TransferError>),
        StoreFailed: Fn(&str, &DbError),
        ReportBug: Fn(Bug) -> Bug,
    {
        let failed = |panic: Bug| -> TransferError { TaskFailed::Panicked(bug(panic)).into() };
        let mut done = |release_id: &str, result: Result<(), &TransferError>| {
            if let Err(panic) = caught_sync(label, || on_done(release_id, result)) {
                bug(panic);
            }
        };
        let store = &self.store;
        let mut lost = computer::LostAnswers::default();
        let mut next_try = originals::NextTry::default();
        // Whether the entries that wait for an original may be tried again.
        let mut try_waiting = false;
        loop {
            // A wait that ended while an entry ran.
            tokio::select! {
                biased;
                () = next_try.due() => try_waiting = true,
                () = std::future::ready(()) => {}
            }
            if std::mem::take(&mut try_waiting) {
                if let Err(error) = store.call(|sql| Extra::try_waiting_on(sql)).await {
                    store_failed(label, &error);
                }
            }
            #[cfg(any(test, feature = "test-utils"))]
            let wakes_heard = self.shared.wakes_sent.load(std::sync::atomic::Ordering::SeqCst);
            let next = match store.read(|sql| Extra::next_up_on(&sql)).await {
                Ok(next) => next,
                Err(error) => {
                    store_failed(label, &error);
                    self.shared.wake.notified().await;
                    continue;
                }
            };
            next_try.looked(next.waiting, &store.clock());
            let (entry, tried_again) = match next {
                NextUp { entry: Some(entry), tried_again, .. } => (entry, tried_again),
                NextUp { entry: None, way, .. } => {
                    #[cfg(any(test, feature = "test-utils"))]
                    self.shared.rest.send_modify(|rest| {
                        rest.parks += 1;
                        rest.wakes_heard = wakes_heard;
                    });
                    // Woken by a change to the queue, or, for a queue that
                    // needs storage, by a change of the way there: the entry
                    // it left waiting may be takeable now.
                    tokio::select! {
                        () = self.shared.wake.notified() => {}
                        () = Extra::way_changed_from(store, way) => try_waiting = true,
                        () = next_try.due() => try_waiting = true,
                    }
                    continue;
                }
            };
            let release_id = entry.release_id.clone();
            let picked = entry.payload.clone();
            let active = ActiveEntry::new(&release_id);

            let started = caught(label, async { start(entry, active).await })
                .await
                .unwrap_or_else(|panic| Err(failed(panic)));
            let (progress, running) = match started {
                Ok(started) => started,
                Err(error) => {
                    error!("{label} failed for release {release_id}: {error}");
                    let (failed_id, failure) =
                        (release_id.clone(), UiError::of(error.category(), &error));
                    match store
                        .call(move |sql| {
                            tables::fail_queued_release_on::<Extra>(sql, &failed_id, &failure)
                        })
                        .await
                    {
                        Ok(true) => done(&release_id, Err(&error)),
                        Ok(false) => debug!("{label} for {release_id} cancelled before it started"),
                        Err(store) => {
                            store_failed(label, &store);
                            self.shared.wake.notified().await;
                        }
                    }
                    continue;
                }
            };
            let RunningOp { abort, outcome } = running;

            self.register(&release_id, abort.clone(), progress);
            let activated = release_id.clone();
            match store
                .call(move |sql| tables::activate_picked_release_on(sql, &activated, &picked))
                .await
            {
                Ok(true) => self.publish_started(&release_id),
                Ok(false) => {
                    self.unregister(&release_id);
                    abort.abort();
                    debug!("{label} for {release_id} cancelled or replaced before it started; aborting");
                    continue;
                }
                Err(store) => {
                    self.unregister(&release_id);
                    abort.abort();
                    store_failed(label, &store);
                    self.shared.wake.notified().await;
                    continue;
                }
            }

            let result = caught(label, outcome).await.unwrap_or_else(|panic| Err(failed(panic)));
            let left_id = release_id.clone();
            if let (Err(error), true) = (&result, Extra::WAITS_FOR_COMPUTER) {
                if let Some(wait) = lost.wait_after(store, error, tried_again).await {
                    let back =
                        store.call(|sql| tables::requeue_active_release_on::<Extra>(sql)).await;
                    self.unregister(&release_id);
                    match back {
                        Ok(true) => {
                            info!("{label} for {release_id} waits for the computer");
                            // A change to the queue ends the wait: the next
                            // look finds what it came to.
                            tokio::select! {
                                () = store.clock().wait_out(wait) => {}
                                () = self.shared.wake.notified() => {}
                            }
                        }
                        Ok(false) => debug!("{label} for {release_id} ended after cancel"),
                        Err(store) => {
                            store_failed(label, &store);
                            self.shared.wake.notified().await;
                        }
                    }
                    continue;
                }
            }
            let left = match &result {
                // The operation's own write ended the entry.
                Ok(Finished(())) => Ok(Left::Ended),
                Err(error) => {
                    let failure = UiError::of(error.category(), error);
                    let original = originals::UnreadOriginal::of(error);
                    store
                        .call(move |sql| {
                            if let Some(original) = &original {
                                if Extra::wait_for_original_on(sql, &left_id, original)? {
                                    return Ok(Left::Waits);
                                }
                            }
                            Ok(
                                if tables::fail_active_release_on::<Extra>(sql, &left_id, &failure)?
                                {
                                    Left::Ended
                                } else {
                                    Left::Cancelled
                                },
                            )
                        })
                        .await
                }
            };
            self.unregister(&release_id);
            match left {
                Ok(Left::Ended) => {
                    if let Err(error) = &result {
                        error!("{label} failed for release {release_id}: {error}");
                    }
                    done(&release_id, result.as_ref().map(|_| ()));
                }
                Ok(Left::Waits) => {
                    info!("{label} for {release_id} waits for an original of its files");
                }
                Ok(Left::Cancelled) => {
                    debug!("{label} for {release_id} ended after cancel; leaving queue as-is")
                }
                Err(store) => {
                    store_failed(label, &store);
                    self.shared.wake.notified().await;
                }
            }
        }
    }
}

impl<Progress> QueuedReleases<DownloadRequest, Progress>
where
    Progress: Clone + PartialEq + Send + Sync + 'static,
{
    /// Queue to pin, in the order given, each of `release_ids` not wholly
    /// pinned on this device, in one write that decides which: the write
    /// skips one waiting, downloading or pinned, queues again, in its place,
    /// one whose download failed, and names each one the library no longer
    /// holds. coven says whether it pins a release's files when the pin runs.
    pub async fn enqueue_pins(
        &self,
        release_ids: Vec<String>,
        created_at: i64,
    ) -> Result<tables::ReleasesQueued, DbError> {
        self.store.call(move |sql| tables::enqueue_pins_on(sql, &release_ids, created_at)).await
    }

    /// Queue to move to this device into `target_dir`, in the order given, each of
    /// `release_ids` that still offers Move to This Device, and return them
    /// (see [`tables::enqueue_moves_to_this_device_on`]).
    #[cfg(desktop)]
    pub async fn enqueue_moves_to_this_device(
        &self,
        release_ids: Vec<String>,
        target_dir: std::path::PathBuf,
        created_at: i64,
    ) -> Result<Vec<String>, DbError> {
        let queued = self
            .store
            .call(move |sql| {
                tables::enqueue_moves_to_this_device_on(sql, &release_ids, &target_dir, created_at)
            })
            .await?;
        if !queued.is_empty() {
            self.wake();
        }
        Ok(queued)
    }
}

#[cfg(desktop)]
impl<Extra: QueuedPayload> QueuedReleases<Extra, u8> {
    /// Record the active entry's percent.
    pub fn set_active_percent(&self, release_id: &str, percent: u8) {
        if !self.set_active_progress(release_id, percent) {
            tracing::warn!(
                release_id,
                percent,
                "ignored active queue percent for a release no task runs"
            );
        }
    }
}

#[cfg(desktop)]
impl<Progress> QueuedReleases<crate::OutputRequest, Progress> {
    /// Every entry of the export and save queue now.
    pub(crate) async fn entries(
        &self,
    ) -> Result<ReleaseQueueSnapshot<crate::OutputRequest, ()>, DbError> {
        self.store.read(|sql| tables::output_queue_on(&sql)).await
    }
}

#[cfg(test)]
#[path = "queued_releases_tests.rs"]
mod tests;
