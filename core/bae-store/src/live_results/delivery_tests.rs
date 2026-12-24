use super::*;
use crate::live_query::CancellableLiveQuery;
use crate::live_results::{Counted, LiveResults};
use crate::test_notes::{add_note, notes_store, topic, Count, Topic};
use crate::{DbError, Store};
use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};

/// A live read of how many notes topic "a" has.
type Notes = LiveResults<coven::LiveQuery<i64, DbError>>;

/// Whether the save that waits on `save` returns now.
async fn returned(save: &mut Delivered) -> bool {
    tokio::select! {
        biased;
        () = save.wait() => true,
        () = std::future::ready(()) => false,
    }
}

/// The save of a test, which waits for `store`'s screen reads from now.
fn save(store: &Store) -> Delivered {
    store.undelivered_changes().delivered("save")
}

/// `query`'s results, handed to the app, which took the first one and asked
/// past it.
async fn screen_read<T: Clone + PartialEq + Send + 'static>(
    store: &Store,
    query: coven::LiveQuery<T, DbError>,
) -> LiveResults<coven::LiveQuery<T, DbError>> {
    let mut results = store.results(query);
    results.delivery().hand_to_app_as("notes");
    drop(take(&mut results).await);
    results
}

/// The next result of `results`, on its way until the test drops its part.
async fn take<L: crate::live_results::CovenLiveQuery>(
    results: &mut LiveResults<L>,
) -> Counted<L::Event> {
    results.next_counted().await.expect("the query answers")
}

fn notes(store: &Store) -> coven::LiveQuery<i64, DbError> {
    store.subscribe_row(Count::from(&topic("a")))
}

/// A save waits for a read that feeds a screen read, as a list's window does,
/// once the app pulls that screen read, and names both.
#[tokio::test]
async fn a_save_waits_for_a_read_that_feeds_a_screen_read() {
    let (store, _tmp) = notes_store().await;
    let screen = store.undelivered_changes().read(None);
    let mut results = store.results(notes(&store));
    results.delivery().feeds(&screen, "window");
    drop(take(&mut results).await);
    add_note(&store, "a", "one").await;
    assert!(returned(&mut save(&store)).await, "the app pulls no list yet");

    screen.hand_to_app_as("NotesListSubscription");
    let mut save = save(&store);
    assert_eq!(save.waiting_for(), ["NotesListSubscription window"]);
    assert!(!returned(&mut save).await);
    drop(take(&mut results).await);
    assert!(returned(&mut save).await);
}

/// A read of topic "a"'s notes whose every run stops, once it has read, until
/// the test lets it go.
struct Gate {
    started: tokio::sync::mpsc::UnboundedReceiver<()>,
    open: std::sync::mpsc::Sender<()>,
}

impl Gate {
    fn on(store: &Store) -> (Self, coven::LiveQuery<i64, DbError>) {
        let (started_sender, started) = tokio::sync::mpsc::unbounded_channel();
        let (open, opened) = std::sync::mpsc::channel();
        let opened = std::sync::Mutex::new(opened);
        let query = notes(store).process(move |count| {
            started_sender.send(()).expect("the test listens");
            opened.lock().expect("one run at a time").recv().expect("the test opens the gate");
            Ok::<_, DbError>(count)
        });
        (Self { started, open }, query)
    }

    /// The gated read, handed to the app past its first result.
    async fn screen_read(store: &Store) -> (Self, Notes) {
        let (mut gate, query) = Self::on(store);
        gate.open.send(()).expect("the query keeps the gate");
        let results = screen_read(store, query).await;
        gate.started.recv().await.expect("the first run started");
        (gate, results)
    }

    /// Start the next run, do `during` while it is under way, then let it
    /// finish and give its result.
    async fn run_while(
        &mut self,
        results: &mut Notes,
        during: impl Future<Output = ()>,
    ) -> Counted<Result<i64, DbError>> {
        let (result, ()) = tokio::join!(take(results), async {
            self.started.recv().await.expect("a run starts");
            during.await;
            self.open.send(()).expect("the run waits for its gate");
        });
        result
    }
}

/// A save waits for a read its write marked until the app takes the result of
/// its next run and asks past it.
#[tokio::test]
async fn a_save_waits_for_a_marked_read_to_deliver() {
    let (store, _tmp) = notes_store().await;
    let mut results = screen_read(&store, notes(&store)).await;
    add_note(&store, "a", "one").await;

    let mut save = save(&store);
    assert!(!returned(&mut save).await, "the marked query has not run");
    let value = take(&mut results).await;
    assert!(!returned(&mut save).await, "the value is on its way");
    drop(value);
    assert!(returned(&mut save).await);
}

#[tokio::test]
async fn a_save_waits_for_the_value_the_app_has_yet_to_ask_past() {
    let (store, _tmp) = notes_store().await;
    let mut results = screen_read(&store, notes(&store)).await;
    add_note(&store, "a", "one").await;
    let value = take(&mut results).await;

    let mut save = save(&store);
    assert!(!returned(&mut save).await);
    drop(value);
    assert!(returned(&mut save).await);
}

/// A read that has not run, one with nothing left to deliver and one the app
/// does not pull keep no save waiting.
#[tokio::test]
async fn a_save_does_not_wait_for_a_read_with_nothing_to_deliver() {
    let (store, _tmp) = notes_store().await;
    let unrun = store.results(notes(&store));
    unrun.delivery().hand_to_app_as("unrun notes");
    let delivered = screen_read(&store, notes(&store)).await;
    assert!(returned(&mut save(&store)).await, "nothing changed");
    drop(delivered);

    let mut core_reader = store.results(notes(&store));
    let held = take(&mut core_reader).await;
    add_note(&store, "a", "one").await;
    assert!(returned(&mut save(&store)).await, "a core reader's value is not a screen's");
    drop(held);
}

#[tokio::test]
async fn a_save_asked_during_a_run_waits_for_its_result() {
    let (store, _tmp) = notes_store().await;
    let (mut gate, mut results) = Gate::screen_read(&store).await;
    add_note(&store, "a", "one").await;

    let mut asked = None;
    let value = gate.run_while(&mut results, async { asked = Some(save(&store)) }).await;
    let mut save = asked.expect("the save asked");
    assert!(!returned(&mut save).await);
    drop(value);
    assert!(returned(&mut save).await);
}

/// While another writer keeps committing, a save waits for two runs of a read
/// at most: a run its commit marked the query during does not answer it, and
/// the run after does, marked again or not.
#[tokio::test]
async fn a_save_waits_for_two_runs_at_most_under_continuous_commits() {
    let (store, _tmp) = notes_store().await;
    let (mut gate, mut results) = Gate::screen_read(&store).await;
    add_note(&store, "a", "one").await;

    let mut asked = None;
    let first = gate
        .run_while(&mut results, async {
            add_note(&store, "a", "two").await;
            asked = Some(save(&store));
        })
        .await;
    let mut save = asked.expect("the save asked");
    drop(first);
    assert!(!returned(&mut save).await, "the run began before the save's commit");

    let second = gate.run_while(&mut results, add_note(&store, "a", "three")).await;
    assert!(!returned(&mut save).await);
    drop(second);
    assert!(returned(&mut save).await, "the query is marked again, for a later commit");
}

/// A run whose result equals the last gives no value, so its saves wait for
/// the last value while the app has yet to ask past it.
#[tokio::test]
async fn a_run_with_an_equal_result_leaves_its_saves_with_the_last_value() {
    let changes = UndeliveredChanges::new(coven::task::HeardBugs::shared());
    let read = changes.read(None);
    read.hand_to_app_as("notes");
    let marked = Arc::new(AtomicBool::new(false));
    let mark = Arc::clone(&marked);
    read.follows(Box::new(move || mark.load(Ordering::SeqCst)));
    let shown = read.begin_run().finish(true);
    let marked_save = || {
        marked.store(true, Ordering::SeqCst);
        let save = changes.delivered("save");
        marked.store(false, Ordering::SeqCst);
        save
    };

    let mut save = marked_save();
    assert!(read.begin_run().finish(false).is_none());
    assert!(!returned(&mut save).await, "the last value is on its way");
    drop(shown);
    assert!(returned(&mut save).await);

    let mut save = marked_save();
    assert!(read.begin_run().finish(false).is_none());
    assert!(returned(&mut save).await, "the app has asked past the last value");
}

#[tokio::test]
async fn a_read_given_to_two_screen_reads_is_reported_as_a_bug() {
    let heard = coven::task::HeardBugs::shared();
    let read = UndeliveredChanges::new(heard.clone()).read(None);

    read.hand_to_app_as("NotesListSubscription");
    read.hand_to_app_as("TopicsListSubscription");

    let bugs: Vec<String> = heard.take().into_iter().map(|bug| bug.message).collect();
    assert_eq!(
        bugs,
        [
            r#"one live read was given to two screen reads, Some("NotesListSubscription") and Some("TopicsListSubscription")"#
        ]
    );
}

#[tokio::test]
async fn a_failed_rerun_ends_the_wait_once_the_app_takes_the_error() {
    let (store, _tmp) = notes_store().await;
    let query = notes(&store).process(|count| match count {
        0 => Ok(count),
        _ => Err(DbError::Io(std::io::Error::other("the read failed"))),
    });
    let mut results = screen_read(&store, query).await;
    add_note(&store, "a", "one").await;

    let mut save = save(&store);
    let failed = take(&mut results).await;
    assert!(failed.value.is_err());
    assert!(!returned(&mut save).await);
    drop(failed);
    assert!(returned(&mut save).await);
}

#[tokio::test]
async fn dropping_a_read_ends_the_wait() {
    let (store, _tmp) = notes_store().await;
    let results = screen_read(&store, notes(&store)).await;
    add_note(&store, "a", "one").await;

    let mut save = save(&store);
    assert!(!returned(&mut save).await);
    drop(results);
    assert!(returned(&mut save).await);
}

/// A live read of the notes of the topic its request names, handed to the app
/// past its first result.
async fn requested_notes(store: &Store) -> CancellableLiveQuery<Topic, Vec<i64>> {
    let read = CancellableLiveQuery::new(
        store.subscribe_reconfigurable(topic("a"), |topic: &Topic| {
            Ok::<_, DbError>(Count::from(topic))
        }),
        tokio_util::sync::CancellationToken::new(),
        coven::task::HeardBugs::shared(),
        store.undelivered_changes(),
    );
    read.delivery().hand_to_app_as("notes");
    drop(read.next_counted().await.expect("the query answers"));
    read
}

/// Cancelling a read ends the wait, for a value on its way too.
#[tokio::test]
async fn cancelling_a_read_ends_the_wait() {
    let (store, _tmp) = notes_store().await;
    let read = requested_notes(&store).await;
    add_note(&store, "a", "one").await;

    let mut save = save(&store);
    let value = read.next_counted().await.expect("the query answers");
    assert!(!returned(&mut save).await);
    read.close().await;
    assert!(returned(&mut save).await);
    drop(value);
}

#[tokio::test]
async fn closing_the_library_ends_the_wait() {
    let (store, _tmp) = notes_store().await;
    let _results = screen_read(&store, notes(&store)).await;
    add_note(&store, "a", "one").await;

    let mut save = save(&store);
    assert!(!returned(&mut save).await);
    store.close().await.expect("the library closes");
    assert!(returned(&mut save).await);
}

/// The result of a request the reader has replaced is dropped, so its saves
/// wait for the result that replaces the rows on screen.
#[tokio::test]
async fn a_result_for_a_replaced_request_moves_the_wait_to_the_next_run() {
    let (store, _tmp) = notes_store().await;
    let read = requested_notes(&store).await;
    add_note(&store, "a", "one").await;
    let mut save = save(&store);

    let (refused_sender, mut refused) = tokio::sync::mpsc::unbounded_channel();
    let answers = move |request: &Topic| {
        let answers = *request == topic("b");
        if !answers {
            refused_sender.send(()).expect("the test listens");
        }
        answers
    };
    let (value, ()) = tokio::join!(read.next_counted_answering(answers), async {
        refused.recv().await.expect("the read drops the result for a");
        assert!(!returned(&mut save).await, "the screen still shows the older rows");
        read.set(topic("b")).expect("the read is open");
    });
    assert!(!returned(&mut save).await);
    drop(value.expect("the query answers"));
    assert!(returned(&mut save).await);
}

/// A value that takes another's place stands for both, so its part ends the
/// waits for both.
#[tokio::test]
async fn a_part_that_joins_two_keeps_the_saves_of_both_waiting() {
    let (store, _tmp) = notes_store().await;
    let mut first = screen_read(&store, notes(&store)).await;
    let mut second = screen_read(&store, notes(&store)).await;
    add_note(&store, "a", "one").await;
    let mut save = save(&store);

    let newer = take(&mut first).await.count;
    let older = take(&mut second).await.count;
    let joined = Undelivered::joined(newer, older);
    assert!(!returned(&mut save).await);
    drop(joined);
    assert!(returned(&mut save).await);
}
