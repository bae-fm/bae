use super::*;
use crate::live_query::CancellableLiveQuery;
use crate::test_notes::{add_note, notes_store, topic, Count, Topic};
use crate::DbError;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};

/// A query that answers each of `results` in turn, then ends. With a gate,
/// its first run says it started and then waits for the gate to open.
struct Answers {
    results: VecDeque<u8>,
    gate: Option<Gate>,
}

/// What the first run of a gated query tells the test, and what it waits for.
struct Gate {
    started: tokio::sync::oneshot::Sender<()>,
    open: std::sync::mpsc::Receiver<()>,
}

impl Answers {
    fn of(results: &[u8]) -> Self {
        Self { results: results.iter().copied().collect(), gate: None }
    }
}

impl LiveQueryEvent for Answers {
    type Event = u8;
}

impl CovenLiveQuery for Answers {
    fn changed(&self) -> impl Future<Output = ()> + Send + 'static {
        std::future::ready(())
    }

    fn run_changed(&mut self) -> Option<u8> {
        if let Some(Gate { started, open }) = self.gate.take() {
            started.send(()).expect("the test waits for the run to start");
            open.recv().expect("the test opens the gate");
        }
        self.results.pop_front()
    }

    fn has_ended(&self) -> bool {
        self.results.is_empty()
    }

    fn revision(_: &u8) -> u64 {
        0
    }

    fn waits(&self) -> Option<coven::ReaderWaits> {
        None
    }

    fn marked(&self) -> Marked {
        Box::new(|| false)
    }
}

#[tokio::test]
async fn it_returns_each_result_then_none_once_the_query_ends() {
    let mut results = LiveResults::new(
        Answers::of(&[1, 2]),
        coven::task::HeardBugs::shared(),
        UndeliveredChanges::new(coven::task::HeardBugs::shared()),
    );
    assert_eq!(results.next().await, Some(1));
    assert_eq!(results.next().await, Some(2));
    assert_eq!(results.next().await, None);
}

/// A reader that stops waiting while the run is on the blocking pool, as a
/// `select!` does, leaves the run's result for the next read.
#[tokio::test]
async fn a_result_whose_reader_stopped_waiting_goes_to_the_next_read() {
    let (started, run_started) = tokio::sync::oneshot::channel();
    let (opens, open) = std::sync::mpsc::channel();
    let query = Answers { gate: Some(Gate { started, open }), ..Answers::of(&[1, 2]) };
    let mut results = LiveResults::new(
        query,
        coven::task::HeardBugs::shared(),
        UndeliveredChanges::new(coven::task::HeardBugs::shared()),
    );
    tokio::select! {
        _ = results.next() => panic!("the run waits for its gate"),
        started = run_started => started.expect("the run starts"),
    }
    opens.send(()).expect("the run waits for its gate");
    assert_eq!(results.next().await, Some(1));
    assert_eq!(results.next().await, Some(2));
}

/// A query's first value counts in its store's count from the query's
/// creation, and each run's result from before the run, until the reader that
/// took it pulls again or the query ends, also while the result waits for a
/// reader that stopped waiting.
#[tokio::test]
async fn a_run_counts_until_a_reader_takes_its_result() {
    let (started, run_started) = tokio::sync::oneshot::channel();
    let (opens, open) = std::sync::mpsc::channel();
    let query = Answers { gate: Some(Gate { started, open }), ..Answers::of(&[1, 2]) };
    let undelivered = UndeliveredChanges::new(coven::task::HeardBugs::shared());
    let mut results =
        LiveResults::new(query, coven::task::HeardBugs::shared(), undelivered.clone());
    assert_eq!(undelivered.count(), 1, "the first value counts from creation");
    assert_eq!(undelivered.core_works(), 1, "a core reader's first value is core's work");

    tokio::select! {
        _ = results.next() => panic!("the run waits for its gate"),
        started = run_started => started.expect("the run starts"),
    }
    assert_eq!(undelivered.count(), 2, "the run counts beside the first value");
    opens.send(()).expect("the run waits for its gate");
    assert_eq!(undelivered.count(), 2, "the result counts until a reader takes it");
    assert_eq!(results.next().await, Some(1));
    assert_eq!(undelivered.count(), 1, "the result counts until its reader pulls again");
    assert_eq!(undelivered.core_works(), 1, "a core reader's held value is core's work");
    assert_eq!(results.next().await, Some(2));
    assert_eq!(undelivered.count(), 1, "the next result counts the same way");
    assert_eq!(results.next().await, None);
    assert_eq!(undelivered.count(), 0, "the query ended");
}

/// A query whose run panics outside the query's own run.
struct Panics;

impl LiveQueryEvent for Panics {
    type Event = u8;
}

impl CovenLiveQuery for Panics {
    fn changed(&self) -> impl Future<Output = ()> + Send + 'static {
        std::future::ready(())
    }

    fn run_changed(&mut self) -> Option<u8> {
        panic!("coven's code around the run panicked")
    }

    fn has_ended(&self) -> bool {
        false
    }

    fn revision(_: &u8) -> u64 {
        0
    }

    fn waits(&self) -> Option<coven::ReaderWaits> {
        None
    }

    fn marked(&self) -> Marked {
        Box::new(|| false)
    }
}

/// A run that panics goes to the bug sink and ends the query: the panic
/// poisons the lock that holds the query, and no later read runs it.
#[tokio::test]
async fn a_run_that_panics_ends_the_query() {
    let heard = coven::task::HeardBugs::shared();
    let mut results = LiveResults::new(
        Panics,
        heard.clone(),
        UndeliveredChanges::new(coven::task::HeardBugs::shared()),
    );
    assert_eq!(results.next().await, None);
    assert_eq!(heard.take().len(), 1);
    assert_eq!(results.next().await, None);
    assert_eq!(heard.take().len(), 0);
}

/// A failed result drops the rows of the result before it, and the next good
/// result brings rows back.
#[tokio::test]
async fn a_failed_result_leaves_no_rows_until_the_query_reads_again() {
    let (store, _tmp) = notes_store().await;
    let fails = Arc::new(AtomicBool::new(false));
    let failing = Arc::clone(&fails);
    let query = store.subscribe_row(Count::from(&topic("a"))).process(move |count| {
        if failing.load(Ordering::SeqCst) {
            return Err(DbError::Io(std::io::Error::other("the read failed")));
        }
        Ok(count)
    });
    let mut latest = LatestRows::new(store.results(query));
    assert_eq!(latest.rows(), None);

    latest.next_counted().await.expect("the query reads").value.unwrap();
    assert_eq!(latest.rows(), Some(&0));

    fails.store(true, Ordering::SeqCst);
    add_note(&store, "a", "one").await;
    assert!(latest.next_counted().await.expect("the query reads").value.is_err());
    assert_eq!(latest.rows(), None);

    fails.store(false, Ordering::SeqCst);
    add_note(&store, "a", "two").await;
    latest.next_counted().await.expect("the query reads").value.unwrap();
    assert_eq!(latest.rows(), Some(&2));
}

/// How much core works on, and how many changes are on their way.
fn counts(store: &crate::Store) -> (usize, usize) {
    (store.core_works(), store.undelivered_live_queries())
}

/// A core reader's first value counts as core's work from the query's
/// creation, as do the value it holds and each query a write marks, until the
/// reader has handled them or ends.
#[tokio::test]
async fn what_a_core_reader_has_yet_to_handle_is_core_s_work() {
    let (store, _tmp) = notes_store().await;
    let mut results = store.results(store.subscribe_row(Count::from(&topic("a"))));
    assert_eq!(counts(&store), (1, 1), "the first value counts from creation");

    assert_eq!(results.next().await.unwrap().unwrap(), 0);
    assert_eq!(counts(&store), (1, 1), "the value is in the reader's hands");

    add_note(&store, "a", "one").await;
    assert_eq!(counts(&store), (2, 2), "the marked query counts beside the value");

    assert_eq!(results.next().await.unwrap().unwrap(), 1);
    assert_eq!(counts(&store), (1, 1));
    drop(results);
    assert_eq!(counts(&store), (0, 0));
}

/// A screen read's first value, held value and marked query wait for the
/// app's turn while no pull is under way, and count as core's work while one
/// is.
#[tokio::test]
async fn a_screen_read_is_core_s_work_only_while_the_app_pulls_it() {
    let (store, _tmp) = notes_store().await;
    let mut results = store.results(store.subscribe_row(Count::from(&topic("a"))));
    let read = results.delivery().clone();
    read.hand_to_app();
    assert_eq!(counts(&store), (0, 1), "the first value waits for a pull");

    let pull = read.pull();
    assert_eq!(counts(&store), (1, 1), "a pull waits on the first value");
    assert_eq!(results.next().await.unwrap().unwrap(), 0);
    drop(pull);
    assert_eq!(counts(&store), (0, 1), "the value the app holds waits for the app");

    add_note(&store, "a", "one").await;
    assert_eq!(counts(&store), (0, 2), "nobody pulls the marked query");
    let pull = read.pull();
    assert_eq!(counts(&store), (2, 2), "a pull moves the value and the marked query");
    drop(pull);
    assert_eq!(counts(&store), (0, 2), "and back as it ends");

    let pull = read.pull();
    assert_eq!(results.next().await.unwrap().unwrap(), 1);
    assert_eq!(counts(&store), (1, 1));
    drop(pull);
    assert_eq!(counts(&store), (0, 1));
}

/// A screen read's new request waits for the app's turn while no pull is under
/// way, and counts as core's work while one is.
#[tokio::test]
async fn a_screen_read_s_new_request_is_core_s_work_only_while_the_app_pulls_it() {
    let (store, _tmp) = notes_store().await;
    add_note(&store, "b", "one").await;
    let read = CancellableLiveQuery::new(
        store.subscribe_reconfigurable(topic("a"), |topic: &Topic| {
            Ok::<_, DbError>(Count::from(topic))
        }),
        tokio_util::sync::CancellationToken::new(),
        coven::task::HeardBugs::shared(),
        store.undelivered_changes(),
    );
    let count = read.delivery().clone();
    count.hand_to_app();
    let pull = count.pull();
    assert_eq!(read.next().await.unwrap().result.unwrap(), [0]);
    drop(pull);

    read.set(topic("b")).unwrap();
    assert_eq!(counts(&store), (0, 2), "nobody pulls the request");
    let pull = count.pull();
    assert_eq!(counts(&store), (2, 2), "a pull moves the request beside the held value");
    drop(pull);
    assert_eq!(counts(&store), (0, 2), "and back as it ends");

    let pull = count.pull();
    assert_eq!(read.next().await.unwrap().result.unwrap(), [1]);
    drop(pull);
    assert_eq!(counts(&store), (0, 1));
}
