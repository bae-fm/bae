use super::*;
use crate::download_snapshot::DownloadRequest;
use crate::release_queue::ReleaseQueueState;
use crate::{OutputKind, OutputRequest};
use bae_diagnostics::{UiError, UiErrorCategory};
use std::collections::BTreeMap;

const RELEASE_A: &str = "0252dedb-ee39-4547-8803-438dbeb57a64";
const RELEASE_B: &str = "64e79a1f-404a-4c34-809a-a3cb44bf1942";

async fn queue() -> (QueuedReleases<DownloadRequest, u8>, bae_util::test_files::TestFolder) {
    queue_of::<DownloadRequest>().await
}

/// A queue over a library that holds both releases.
async fn queue_of<Extra: QueuedPayload>(
) -> (QueuedReleases<Extra, u8>, bae_util::test_files::TestFolder) {
    let tmp = bae_util::test_files::TestFolder::new();
    let db = Store::new_test(crate::TEST_SCHEMA, tmp.path(), Arc::new(coven::SystemClock)).await;
    // The queue takes only releases the library holds.
    bae_records::test_fixtures::person_album_release()
        .release(bae_records::test_fixtures::ALBUM_A, RELEASE_B)
        .write(&bae_records::test_fixtures::test_records(&db))
        .await;
    (QueuedReleases::new(db), tmp)
}

fn entry(release_id: &str) -> ReleaseQueueEntry<DownloadRequest> {
    ReleaseQueueEntry {
        release_id: release_id.to_string(),
        created_at: 0,
        payload: DownloadRequest::Pin,
    }
}

/// Each entry's phase in the table, in order.
async fn phases(
    queue: &QueuedReleases<DownloadRequest, u8>,
) -> Vec<(String, ReleaseQueueState<()>)> {
    queue
        .snapshot()
        .await
        .unwrap()
        .rows
        .into_iter()
        .map(|row| (row.op.release_id, row.op.state))
        .collect()
}

/// Wait until the table holds what `done` looks for.
async fn until(
    queue: &QueuedReleases<DownloadRequest, u8>,
    done: impl Fn(&[(String, ReleaseQueueState<()>)]) -> bool,
) -> Vec<(String, ReleaseQueueState<()>)> {
    let mut values = queue.subscribe();
    loop {
        let rows: Vec<_> = values
            .next_inline()
            .await
            .expect("the query stays open")
            .unwrap()
            .rows
            .into_iter()
            .map(|row| (row.op.release_id, row.op.state))
            .collect();
        if done(&rows) {
            return rows;
        }
    }
}

/// Each outcome the worker reported: the release, and its failure.
#[derive(Default)]
struct OutcomeLog {
    outcomes: Mutex<Vec<(String, Result<(), String>)>>,
    recorded: tokio::sync::Notify,
}

impl OutcomeLog {
    fn push(&self, release_id: &str, result: Result<(), String>) {
        self.outcomes.lock().unwrap().push((release_id.to_string(), result));
        self.recorded.notify_waiters();
    }

    fn is_empty(&self) -> bool {
        self.outcomes.lock().unwrap().is_empty()
    }
}

type Outcomes = Arc<OutcomeLog>;

/// Run the worker over `queue` with `start`, recording each outcome it
/// reports.
fn worker<Start, StartFut, Fut>(
    queue: &QueuedReleases<DownloadRequest, u8>,
    mut start: Start,
) -> (tokio::task::JoinHandle<()>, Outcomes)
where
    Start: FnMut(ReleaseQueueEntry<DownloadRequest>, Ending) -> StartFut + Send + 'static,
    StartFut: Future<Output = Result<(u8, RunningOp<Fut>), TransferError>> + Send,
    Fut: Future<Output = Result<Finished, TransferError>> + Send,
{
    let done: Outcomes = Arc::default();
    let worker_queue = queue.clone();
    let recorded = done.clone();
    let task = bae_util::test_spawn::task(async move {
        let ending = worker_queue.clone();
        worker_queue
            .run_serial(
                "Test",
                move |entry, active| start(entry, Ending { queue: ending.clone(), active }),
                move |release_id, result| {
                    recorded
                        .push(release_id, result.map_err(|error: &TransferError| error.to_string()))
                },
                |label, error| panic!("{label}: the queue's table failed: {error}"),
                |failed| panic!("an entry's work panicked: {failed}"),
            )
            .await
    });
    (task, done)
}

/// Wait until the worker has reported `count` outcomes. It reports an
/// entry's outcome after the entry has left the table, so the table emptying
/// does not yet say the outcome is in.
async fn reported(done: &Outcomes, count: usize) -> Vec<(String, Result<(), String>)> {
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        loop {
            // Register for the next outcome before reading, so one that lands
            // between the read and the wait is not missed.
            let recorded = done.recorded.notified();
            tokio::pin!(recorded);
            recorded.as_mut().enable();
            {
                let outcomes = done.outcomes.lock().unwrap();
                if outcomes.len() >= count {
                    return outcomes.clone();
                }
            }
            recorded.await;
        }
    })
    .await
    .expect("the worker reports the outcomes")
}

/// What a test's operation ends its entry with.
struct Ending {
    queue: QueuedReleases<DownloadRequest, u8>,
    active: ActiveEntry<DownloadRequest>,
}

impl Ending {
    /// A spawned task's abort handle and the outcome it yields, mapping a
    /// panic to a failure that names it; once the task is done, the entry
    /// ends in a write of its own.
    fn spawned(
        self,
        task: tokio::task::JoinHandle<()>,
    ) -> RunningOp<impl Future<Output = Result<Finished, TransferError>>> {
        let abort = task.abort_handle();
        RunningOp::new(abort, async move {
            match task.await {
                Ok(()) => {}
                Err(join_error) if join_error.is_cancelled() => {
                    return Err(TransferError::Storage("cancelled".to_string()))
                }
                Err(join_error) => {
                    return Err(TransferError::Storage(format!("task panicked: {join_error}")))
                }
            }
            self.finish().await
        })
    }

    /// End the entry in a write of its own.
    async fn finish(self) -> Result<Finished, TransferError> {
        let Ending { queue, active } = self;
        queue
            .store
            .call(move |sql| active.finish_on(sql))
            .await
            .map_err(|error| TransferError::Storage(error.to_string()))
    }
}

/// A finished entry leaves the queue and the next one starts; its outcome is
/// reported once.
#[tokio::test]
async fn a_finished_entry_leaves_and_the_next_starts() {
    let (queue, _tmp) = queue().await;
    queue.enqueue_all(vec![entry(RELEASE_A), entry(RELEASE_B)]).await.unwrap();
    let (task, done) = worker(&queue, |_entry, ending| async move {
        Ok((0, ending.spawned(bae_util::test_spawn::task(async {}))))
    });

    let outcomes = reported(&done, 2).await;
    task.abort();
    assert_eq!(outcomes, vec![(RELEASE_A.to_string(), Ok(())), (RELEASE_B.to_string(), Ok(()))]);
    assert!(phases(&queue).await.is_empty());
}

/// A queued operation whose task panics leaves the release failed with the
/// panic in its message — a panicked task says so, rather than surfacing as
/// whatever its progress channel looked like on the way down.
#[tokio::test]
async fn a_panicking_operation_marks_the_release_failed_with_the_panic() {
    let (queue, _tmp) = queue().await;
    queue.enqueue_all(vec![entry(RELEASE_A)]).await.unwrap();
    let (task, _done) = worker(&queue, |_entry, ending| async move {
        Ok((0, ending.spawned(bae_util::test_spawn::task(async { panic!("boom") }))))
    });

    let rows =
        until(&queue, |rows| matches!(rows.first(), Some((_, ReleaseQueueState::Failed { .. }))))
            .await;
    task.abort();
    let ReleaseQueueState::Failed { error: UiError::Diagnostic { detail, .. } } = &rows[0].1 else {
        unreachable!()
    };
    assert!(detail.contains("panicked"), "the failure names the panic, got: {detail}");
}

/// An entry whose work panics in the worker itself fails, the panic is
/// reported once, and the worker goes on to the next entry.
#[tokio::test]
async fn an_entry_that_panics_fails_and_the_next_one_runs() {
    let (queue, _tmp) = queue().await;
    queue.enqueue_all(vec![entry(RELEASE_A), entry(RELEASE_B)]).await.unwrap();
    let bugs: Arc<Mutex<Vec<bae_util::task_failure::Bug>>> = Arc::default();
    let done: Outcomes = Arc::default();
    let worker_queue = queue.clone();
    let ending_queue = queue.clone();
    let (recorded, reports) = (done.clone(), bugs.clone());
    let task = bae_util::test_spawn::task(async move {
        worker_queue
            .run_serial(
                "Test",
                move |entry: ReleaseQueueEntry<DownloadRequest>, active| {
                    let ending = Ending { queue: ending_queue.clone(), active };
                    async move {
                        let abort = bae_util::test_spawn::task(async {}).abort_handle();
                        let panics = entry.release_id == RELEASE_A;
                        Ok((
                            0,
                            RunningOp::new(abort, async move {
                                if panics {
                                    panic!("the entry's work broke");
                                }
                                ending.finish().await
                            }),
                        ))
                    }
                },
                move |release_id, result| {
                    recorded
                        .push(release_id, result.map_err(|error: &TransferError| error.to_string()))
                },
                |label, error| panic!("{label}: the queue's table failed: {error}"),
                move |failed| {
                    reports.lock().unwrap().push(failed.clone());
                    failed
                },
            )
            .await
    });

    let outcomes = reported(&done, 2).await;
    task.abort();
    assert!(
        matches!(&outcomes[0], (release, Err(error)) if release == RELEASE_A && error.contains("panicked")),
        "{outcomes:?}"
    );
    assert_eq!(outcomes[1], (RELEASE_B.to_string(), Ok(())));
    assert!(matches!(
        phases(&queue).await.as_slice(),
        [(release, ReleaseQueueState::Failed { .. })] if release == RELEASE_A
    ));
    assert_eq!(bugs.lock().unwrap().len(), 1, "{:?}", bugs.lock().unwrap());
}

/// A download that got no answer from the computer that keeps the library goes
/// back to its place and is tried again, although no pass says that the
/// computer is away.
#[tokio::test]
async fn a_download_that_loses_the_computer_is_tried_again() {
    let (queue, _tmp) = queue().await;
    queue.store.setup_own_computer_storage(&|_| ()).await.unwrap();
    queue.enqueue_all(vec![entry(RELEASE_A)]).await.unwrap();
    let wake = queue.shared.clone();
    let tries = Arc::new(std::sync::atomic::AtomicU32::new(0));
    let counted = tries.clone();
    let (task, done) = worker(&queue, move |_entry, ending| {
        let first = counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0;
        // Ends the wait before the second try.
        wake.wake.notify_one();
        async move {
            let task = bae_util::test_spawn::task(async {});
            let work = if first {
                RunningOp::new(task.abort_handle(), async { Err(not_reached()) }).boxed()
            } else {
                ending.spawned(task).boxed()
            };
            Ok((0, work))
        }
    });

    let outcomes = reported(&done, 1).await;
    task.abort();
    assert_eq!(outcomes, [(RELEASE_A.to_string(), Ok(()))]);
    assert_eq!(tries.load(std::sync::atomic::Ordering::SeqCst), 2);
}

/// The queue waits for a computer in a library that one keeps. In another, the
/// same failure stands.
#[tokio::test]
async fn a_download_waits_for_no_computer_in_a_library_that_none_keeps() {
    let (queue, _tmp) = queue().await;
    queue.enqueue_all(vec![entry(RELEASE_A)]).await.unwrap();
    let (task, done) = worker(&queue, |_entry, _ending| async move {
        let abort = bae_util::test_spawn::task(async {}).abort_handle();
        Ok((0, RunningOp::new(abort, async { Err(not_reached()) })))
    });

    reported(&done, 1).await;
    task.abort();
    assert!(matches!(
        phases(&queue).await.as_slice(),
        [(release, ReleaseQueueState::Failed { .. })] if release == RELEASE_A
    ));
}

/// A queue with pins of two releases, and the coven file of the first one's one
/// file.
async fn two_pins(
) -> (QueuedReleases<DownloadRequest, u8>, bae_util::test_files::TestFolder, String) {
    let (queue, tmp) = queue().await;
    bae_records::test_fixtures::storage_listing::import_file(
        &queue.store,
        &tmp,
        RELEASE_A,
        "track.flac",
        bae_util::content_type::ContentType::Flac,
    )
    .await;
    let records = bae_records::test_fixtures::test_records(&queue.store);
    let file = records.get_files_for_release(RELEASE_A).await.unwrap()[0].file;
    queue.enqueue_all(vec![entry(RELEASE_A), entry(RELEASE_B)]).await.unwrap();
    (queue, tmp, file.to_string())
}

/// The failure of a pin whose `file` the computer that keeps the library can't
/// find.
fn missing_original(store: &Store, file: &str) -> TransferError {
    let error = coven::FileReadError::OriginalUnavailable {
        id: file.to_string(),
        device: store.device_id(),
        problem: coven::OriginalProblem::Missing,
    };
    TransferError::file_read("pin release", error)
}

/// Work that fails with `failure`, or ends its entry when there is none.
fn ends_with(
    failure: Option<TransferError>,
    ending: Ending,
) -> RunningOp<std::pin::Pin<Box<dyn Future<Output = Result<Finished, TransferError>> + Send>>> {
    let task = bae_util::test_spawn::task(async {});
    match failure {
        Some(error) => RunningOp::new(task.abort_handle(), async { Err(error) }).boxed(),
        None => ending.spawned(task).boxed(),
    }
}

/// A pin whose original the computer that keeps the library can't read waits in
/// its place while the next one downloads. It is tried again as the queue is
/// asked to, and ends once it can be read.
#[tokio::test]
async fn a_pin_that_waits_for_an_original_lets_the_next_one_go_on() {
    let (queue, _tmp, file) = two_pins().await;
    let back = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let readable = back.clone();
    let store = queue.store.clone();
    let (task, done) = worker(&queue, move |entry, ending| {
        let missing = (entry.release_id == RELEASE_A
            && !readable.load(std::sync::atomic::Ordering::SeqCst))
        .then(|| missing_original(&store, &file));
        std::future::ready(Ok((0, ends_with(missing, ending))))
    });

    assert_eq!(reported(&done, 1).await, [(RELEASE_B.to_string(), Ok(()))]);
    back.store(true, std::sync::atomic::Ordering::SeqCst);
    queue.try_waiting().await.unwrap();
    let outcomes = reported(&done, 2).await;
    task.abort();
    assert_eq!(outcomes[1], (RELEASE_A.to_string(), Ok(())));
}

/// A pin that waits for an original and is tried while this device isn't
/// connected to storage is tried again, where a pin that waits for none fails.
#[tokio::test]
async fn a_pin_that_waits_for_an_original_outlasts_a_lost_connection() {
    let (queue, _tmp, file) = two_pins().await;
    let tries = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let (counted, store) = (tries.clone(), queue.store.clone());
    let (task, done) = worker(&queue, move |entry, ending| {
        let no_storage =
            || TransferError::file_read("pin release", coven::FileReadError::NoStorage);
        let failure = if entry.release_id == RELEASE_B {
            Some(no_storage())
        } else {
            match counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst) {
                0 => Some(missing_original(&store, &file)),
                1 => Some(no_storage()),
                _ => None,
            }
        };
        std::future::ready(Ok((0, ends_with(failure, ending))))
    });

    let outcomes = reported(&done, 1).await;
    assert!(matches!(outcomes.as_slice(), [(release, Err(_))] if release == RELEASE_B));
    queue.try_waiting().await.unwrap();
    let outcomes = reported(&done, 2).await;
    task.abort();
    assert_eq!(outcomes[1], (RELEASE_A.to_string(), Ok(())));
    assert_eq!(tries.load(std::sync::atomic::Ordering::SeqCst), 3);
}

/// A cancel landing between the worker picking a release and starting it
/// stops the work just spawned, and the entry is neither failed nor
/// re-added.
#[tokio::test]
async fn a_cancel_before_the_start_aborts_the_work() {
    let (queue, _tmp) = queue().await;
    queue.enqueue_all(vec![entry(RELEASE_A)]).await.unwrap();
    let (work_tx, work_rx) = tokio::sync::oneshot::channel();
    let work = Arc::new(Mutex::new(Some(work_tx)));
    let canceller = queue.clone();
    let spawned_work = work.clone();
    let (task, done) = worker(&queue, move |entry, _ending| {
        let canceller = canceller.clone();
        let spawned_work = spawned_work.clone();
        async move {
            canceller.cancel(&entry.release_id).await.unwrap();
            let pending = bae_util::test_spawn::task(std::future::pending::<()>());
            let abort = pending.abort_handle();
            if let Some(work) = spawned_work.lock().unwrap().take() {
                work.send(pending).expect("the test waits for the work");
            }
            Ok((
                0,
                RunningOp::new(abort, async {
                    Err(TransferError::Storage("aborted before it ran".to_string()))
                }),
            ))
        }
    });

    let pending = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, work_rx)
        .await
        .expect("the worker starts the work")
        .expect("the start hands over the work");
    let ended = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, pending)
        .await
        .expect("the cancelled start aborts the work just spawned");
    assert!(ended.unwrap_err().is_cancelled());
    task.abort();
    assert!(phases(&queue).await.is_empty());
    assert!(done.is_empty(), "a cancel is not an outcome");
}

/// An entry that does something else by the time its work would start, as a
/// waiting pin a move-to-this-device took the place of, does not start the
/// work picked for it: that work is aborted, and the entry starts as it reads.
#[tokio::test]
async fn work_the_entry_no_longer_names_does_not_start() {
    let (queue, _tmp) = queue().await;
    queue.enqueue_all(vec![entry(RELEASE_A)]).await.unwrap();
    // The pin's task keeps the sender until it is aborted.
    let (pin_alive, pin_ended) = tokio::sync::oneshot::channel::<()>();
    let pin_alive = Arc::new(Mutex::new(Some(pin_alive)));
    let replacer = queue.clone();
    let moving = DownloadRequest::MoveToThisDevice { target_dir: "picked".into() };
    let (task, done) = worker(&queue, move |picked, ending| {
        let replacer = replacer.clone();
        let pin_alive = pin_alive.clone();
        let moving = moving.clone();
        async move {
            let work = if picked.payload == DownloadRequest::Pin {
                replacer.cancel(&picked.release_id).await.unwrap();
                replacer
                    .enqueue_all(vec![ReleaseQueueEntry { payload: moving, ..picked }])
                    .await
                    .unwrap();
                let alive = pin_alive.lock().unwrap().take().expect("the pin starts once");
                bae_util::test_spawn::task(async move {
                    let _alive = alive;
                    std::future::pending::<()>().await
                })
            } else {
                assert_eq!(picked.payload, moving);
                bae_util::test_spawn::task(async {})
            };
            Ok((0, ending.spawned(work)))
        }
    });

    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, pin_ended)
        .await
        .expect("the refused start aborts the pin's work")
        .expect_err("the pin's work sends nothing");
    assert_eq!(reported(&done, 1).await, vec![(RELEASE_A.to_string(), Ok(()))]);
    assert!(phases(&queue).await.is_empty());
    task.abort();
}

/// A cancel while the work runs aborts it; the entry is gone, its progress
/// with it, and the cancel is no failure.
#[tokio::test]
async fn a_cancel_while_running_aborts_the_work_and_is_no_failure() {
    let (queue, _tmp) = queue().await;
    queue.enqueue_all(vec![entry(RELEASE_A)]).await.unwrap();
    let (task, done) = worker(&queue, |_entry, ending| async move {
        Ok((7, ending.spawned(bae_util::test_spawn::task(std::future::pending::<()>()))))
    });
    let mut transfers = queue.watch_transfers();
    transfers.until(|transfers| transfers.get(RELEASE_A) == Some(&7)).await.unwrap();
    assert_eq!(
        phases(&queue).await,
        vec![(RELEASE_A.to_string(), ReleaseQueueState::Active { progress: () })]
    );

    queue.cancel(RELEASE_A).await.unwrap();
    transfers.until(|transfers| transfers.is_empty()).await.unwrap();
    assert!(phases(&queue).await.is_empty());
    // The worker has seen the abort once it starts the next entry.
    queue.enqueue_all(vec![entry(RELEASE_B)]).await.unwrap();
    transfers.until(|transfers| transfers.contains_key(RELEASE_B)).await.unwrap();
    task.abort();
    assert!(done.is_empty(), "a cancel is not an outcome");
}

/// Progress for the running entry is published once it has started; for
/// any other release it changes nothing.
#[tokio::test]
async fn progress_is_the_running_entrys_alone() {
    let (queue, _tmp) = queue().await;
    queue.enqueue_all(vec![entry(RELEASE_A)]).await.unwrap();
    let (task, _done) = worker(&queue, |_entry, ending| async move {
        Ok((0, ending.spawned(bae_util::test_spawn::task(std::future::pending::<()>()))))
    });
    let mut transfers = queue.watch_transfers();
    transfers.until(|transfers| transfers.contains_key(RELEASE_A)).await.unwrap();

    assert!(queue.set_active_progress(RELEASE_A, 50));
    assert!(!queue.set_active_progress(RELEASE_B, 10));
    assert_eq!(
        transfers.until(|transfers| transfers.get(RELEASE_A) == Some(&50)).await.unwrap(),
        BTreeMap::from([(RELEASE_A.to_string(), 50)])
    );
    assert_eq!(queue.active_progress(), BTreeMap::from([(RELEASE_A.to_string(), 50)]));
    task.abort();
}

/// A paused queue starts nothing until it resumes.
#[tokio::test]
async fn a_paused_queue_starts_nothing_until_it_resumes() {
    let (queue, _tmp) = queue().await;
    queue.set_paused(true).await.unwrap();
    queue.enqueue_all(vec![entry(RELEASE_A)]).await.unwrap();
    let (task, done) = worker(&queue, |_entry, ending| async move {
        Ok((0, ending.spawned(bae_util::test_spawn::task(async {}))))
    });
    // The worker read the paused queue as holding nothing to start and parked.
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, queue.parked(1))
        .await
        .expect("the worker parks on the paused queue");
    assert_eq!(phases(&queue).await, vec![(RELEASE_A.to_string(), ReleaseQueueState::Queued)]);

    queue.set_paused(false).await.unwrap();
    assert_eq!(reported(&done, 1).await.len(), 1);
    task.abort();
    assert!(phases(&queue).await.is_empty());
}

/// Pausing while a task runs stops it at once, without waiting for it to
/// finish; its entry stays queued and is no failure, and resuming runs it
/// again.
#[tokio::test]
async fn a_pause_while_running_stops_the_work_and_a_resume_runs_it_again() {
    let (queue, _tmp) = queue().await;
    queue.enqueue_all(vec![entry(RELEASE_A)]).await.unwrap();
    let starts = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counted = starts.clone();
    let (task, done) = worker(&queue, move |_entry, ending| {
        // The first run never finishes by itself; the second does.
        let first = counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0;
        async move {
            let work = if first {
                bae_util::test_spawn::task(std::future::pending::<()>())
            } else {
                bae_util::test_spawn::task(async {})
            };
            Ok((7, ending.spawned(work)))
        }
    });
    let mut transfers = queue.watch_transfers();
    transfers.until(|transfers| transfers.get(RELEASE_A) == Some(&7)).await.unwrap();

    queue.set_paused(true).await.unwrap();
    transfers.until(|transfers| transfers.is_empty()).await.unwrap();
    // The worker saw the stopped task end and parked on the paused queue.
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, queue.parked(1))
        .await
        .expect("the worker parks once the work is stopped");
    assert_eq!(phases(&queue).await, vec![(RELEASE_A.to_string(), ReleaseQueueState::Queued)]);
    assert!(done.is_empty(), "a pause is not an outcome");

    queue.set_paused(false).await.unwrap();
    assert_eq!(reported(&done, 1).await, vec![(RELEASE_A.to_string(), Ok(()))]);
    task.abort();
    assert_eq!(starts.load(std::sync::atomic::Ordering::SeqCst), 2);
    assert!(phases(&queue).await.is_empty());
}

/// The failure the queue's reads give of `entry` once the worker's start of it
/// failed with `error`.
async fn kept_failure<Extra: QueuedPayload>(
    entry: ReleaseQueueEntry<Extra>,
    error: TransferError,
) -> (UiErrorCategory, String) {
    let (queue, _tmp) = queue_of::<Extra>().await;
    queue.enqueue_all(vec![entry]).await.unwrap();
    let worker_queue = queue.clone();
    let task = bae_util::test_spawn::task(async move {
        let mut error = Some(error);
        worker_queue
            .run_serial(
                "Test",
                move |_entry, _active| {
                    let error = error.take().expect("the queue's one entry starts once");
                    std::future::ready(Err::<
                        (u8, RunningOp<std::future::Pending<Result<Finished, TransferError>>>),
                        _,
                    >(error))
                },
                |_release_id, _result| {},
                |label, error| panic!("{label}: the queue's table failed: {error}"),
                |failed| panic!("an entry's work panicked: {failed}"),
            )
            .await
    });
    let mut values = queue.subscribe();
    let failure = loop {
        let snapshot = values.next_inline().await.expect("the query stays open").unwrap();
        if let ReleaseQueueState::Failed { error } = &snapshot.rows[0].op.state {
            break error.clone();
        }
    };
    task.abort();
    let UiError::Diagnostic { category, detail, .. } = failure;
    (category, detail)
}

fn export(release_id: &str) -> ReleaseQueueEntry<OutputRequest> {
    ReleaseQueueEntry {
        release_id: release_id.to_string(),
        created_at: 0,
        payload: OutputRequest { kind: OutputKind::Export, target_dir: "/exports".into() },
    }
}

fn full_disk() -> TransferError {
    TransferError::Io(std::io::Error::from_raw_os_error(bae_diagnostics::FULL_DISK_SYSTEM_ERROR))
}

fn offline() -> TransferError {
    TransferError::file_read(
        "pin release",
        coven::FileReadError::Storage(coven::StorageError::from(coven::StorageFailure::Network)),
    )
}

fn not_reached() -> TransferError {
    TransferError::file_read(
        "pin release",
        coven::FileReadError::Storage(coven::StorageError::from(
            coven::StorageFailure::ComputerNotReached,
        )),
    )
}

#[tokio::test]
async fn a_full_disk_download_reads_back_with_its_category() {
    assert_eq!(
        kept_failure(entry(RELEASE_A), full_disk()).await,
        (UiErrorCategory::DiskFull, full_disk().to_string())
    );
}

#[tokio::test]
async fn an_offline_download_reads_back_with_its_category() {
    assert_eq!(
        kept_failure(entry(RELEASE_A), offline()).await,
        (UiErrorCategory::Storage(coven::StorageFailure::Network), offline().to_string())
    );
}

#[tokio::test]
async fn a_full_disk_export_reads_back_with_its_category() {
    assert_eq!(
        kept_failure(export(RELEASE_A), full_disk()).await,
        (UiErrorCategory::DiskFull, full_disk().to_string())
    );
}

#[tokio::test]
async fn an_offline_export_reads_back_with_its_category() {
    assert_eq!(
        kept_failure(export(RELEASE_A), offline()).await,
        (UiErrorCategory::Storage(coven::StorageFailure::Network), offline().to_string())
    );
}
