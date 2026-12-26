//! A coven live query that async code takes results from.
//!
//! A coven live query needs no runtime: its `changed()` future resolves once
//! a write changed what it read or a new request came, and `run_changed()`
//! runs it on the calling thread. An async app awaits `changed()` and runs
//! `run_changed()` on a blocking thread, so no thread waits while a write
//! leaves the result equal (coven's api.md, E4). [`LiveResults`] does
//! that for every async reader of a live query in bae.
//!
//! Each result has a part ([`Undelivered`]) that lasts until its reader asks
//! for the next one, so that a save's call can wait until the app has the new
//! rows of each screen read the save changed (spec §11.1). A reader that
//! handles a result takes it with [`LiveResults::next`], and asks again only
//! after it handled it. A reader that passes a result on to another reader
//! takes it with [`LiveResults::next_counted`] and passes its part along
//! ([`Counted`]), so that only the last reader, such as the one the app calls,
//! ends it.
//!
//! In debug builds, coven also counts a live query that a write changed until
//! its run returns, and the store's [`UndeliveredChanges`] counts the parts,
//! a query's first value from the query's creation among them. A test that
//! waits for both counts to read zero waits until each change has reached the
//! screen. Each live read has its own share ([`ReadDelivery`]), which says
//! whether what it counts is core's work or waits for the app (spec §11.5).

use coven::task::{BugSinkRef, TaskFailed};
use std::future::Future;
use std::sync::{Arc, Mutex};

#[cfg(debug_assertions)]
mod counting;
#[cfg(not(debug_assertions))]
#[path = "live_results/uncounted.rs"]
mod counting;
mod delivery;
pub use counting::ScreenPull;
pub use delivery::{Delivered, Marked, ReadDelivery, Undelivered, UndeliveredChanges};

/// What one result of a coven live query is: a value or the query's error,
/// and for a query with a request, the request and revision it answers. This
/// trait holds for every query, so a type that holds a [`LiveResults`] needs
/// no bounds of its own.
pub trait LiveQueryEvent {
    type Event;
}

impl<T, E> LiveQueryEvent for coven::LiveQuery<T, E> {
    type Event = Result<T, E>;
}

impl<Q, T, E> LiveQueryEvent for coven::ReconfigurableLiveQuery<Q, T, E> {
    type Event = coven::ReconfigurableLiveQueryEvent<Q, T, E>;
}

/// A coven live query, with or without a request: what [`LiveResults`]
/// takes results from.
pub trait CovenLiveQuery: LiveQueryEvent<Event: Send + 'static> + Send + 'static {
    /// Resolves once `run_changed` has something to do.
    fn changed(&self) -> impl Future<Output = ()> + Send + 'static;
    /// Runs the query once if something changed; `None` when nothing did,
    /// when the result equals the last, and once the query has ended.
    fn run_changed(&mut self) -> Option<Self::Event>;
    /// Whether the query answers nothing more.
    fn has_ended(&self) -> bool;
    /// The revision of the request `event` answers. A query whose request is
    /// never replaced has one request, of revision 0.
    fn revision(event: &Self::Event) -> u64;
    /// Where coven hears that the query's reader waits for it, `None` for a
    /// stand-in that no write marks.
    fn waits(&self) -> Option<coven::ReaderWaits>;
    /// Whether a commit has marked the query to run again, asked from any
    /// thread while the query runs or waits.
    fn marked(&self) -> Marked;
}

impl<T, E> CovenLiveQuery for coven::LiveQuery<T, E>
where
    T: Clone + PartialEq + Send + 'static,
    E: From<coven::DbError> + coven::task::CarriesBug + Send + 'static,
{
    fn changed(&self) -> impl Future<Output = ()> + Send + 'static {
        coven::LiveQuery::changed(self)
    }

    fn run_changed(&mut self) -> Option<Self::Event> {
        coven::LiveQuery::run_changed(self)
    }

    fn has_ended(&self) -> bool {
        coven::LiveQuery::has_ended(self)
    }

    fn revision(_: &Self::Event) -> u64 {
        0
    }

    fn waits(&self) -> Option<coven::ReaderWaits> {
        Some(coven::LiveQuery::waits(self))
    }

    fn marked(&self) -> Marked {
        let mark = coven::LiveQuery::mark(self);
        Box::new(move || mark.is_set())
    }
}

impl<Q, T, E> CovenLiveQuery for coven::ReconfigurableLiveQuery<Q, T, E>
where
    Q: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + PartialEq + Send + 'static,
    E: From<coven::DbError> + coven::task::CarriesBug + Send + 'static,
{
    fn changed(&self) -> impl Future<Output = ()> + Send + 'static {
        coven::ReconfigurableLiveQuery::changed(self)
    }

    fn run_changed(&mut self) -> Option<Self::Event> {
        coven::ReconfigurableLiveQuery::run_changed(self)
    }

    fn has_ended(&self) -> bool {
        coven::ReconfigurableLiveQuery::has_ended(self)
    }

    fn revision(event: &Self::Event) -> u64 {
        event.revision.0
    }

    fn waits(&self) -> Option<coven::ReaderWaits> {
        Some(coven::ReconfigurableLiveQuery::waits(self))
    }

    fn marked(&self) -> Marked {
        let mark = coven::ReconfigurableLiveQuery::mark(self);
        Box::new(move || mark.is_set())
    }
}

/// The query and a result its run produced after its reader stopped
/// waiting, which the next read returns.
struct Held<L: LiveQueryEvent> {
    query: L,
    unread: Option<(L::Event, Undelivered)>,
}

/// A value on its way to the reader that handles it, with the part that lasts
/// until that reader asks for the next one. A value
/// that came from no live query's run, such as a transfer's progress, has
/// none.
pub struct Counted<T> {
    pub value: T,
    count: Option<Undelivered>,
}

impl<T> Counted<T> {
    /// `value` with the part that goes with it.
    pub fn new(value: T, count: Option<Undelivered>) -> Self {
        Self { value, count }
    }

    /// The value and its part, for a reader that passes them on apart.
    pub fn into_parts(self) -> (T, Option<Undelivered>) {
        (self.value, self.count)
    }

    /// `change` of the value, with the same part.
    pub fn map<U>(self, change: impl FnOnce(T) -> U) -> Counted<U> {
        Counted { value: change(self.value), count: self.count }
    }

    /// `value`, which came from no live query's run.
    pub fn uncounted(value: T) -> Self {
        Self { value, count: None }
    }
}

/// The parts a reader keeps for what it last took, until it asks for the next
/// or ends.
#[derive(Default)]
pub struct Handed {
    held: Vec<Undelivered>,
    /// Whether the reader ended, so that it keeps no more.
    ended: bool,
}

impl Handed {
    /// The value of `counted`, whose part the reader keeps.
    pub fn hold<T>(&mut self, counted: Counted<T>) -> T {
        self.hold_part(counted.count);
        counted.value
    }

    /// Keep `count`, a part of what the reader takes now.
    pub fn hold_part(&mut self, count: Option<Undelivered>) {
        if !self.ended {
            self.held.extend(count);
        }
    }

    /// The reader asks for the next value: it has handled what it took.
    pub fn asks_again(&mut self) {
        self.held.clear();
    }

    /// The reader ended, and takes nothing more.
    pub fn end(&mut self) {
        self.held.clear();
        self.ended = true;
    }
}

/// A live query whose results async code takes one at a time. Each run goes
/// to the blocking pool, and a run whose reader stopped waiting keeps its
/// result for the next read, so a reader that drops [`Self::next`], as a
/// `select!` does, loses no result.
pub struct LiveResults<L: LiveQueryEvent> {
    held: Arc<Mutex<Held<L>>>,
    /// Where a panic of a run no reader waits for goes.
    bugs: BugSinkRef,
    /// The query's share of the changes of the store whose query this is.
    delivery: ReadDelivery,
    /// The part of the count of the query's first value, until a reader takes
    /// a result.
    first: Option<Undelivered>,
    /// The part of the count of the result [`Self::next`] last returned,
    /// until the reader asks again.
    handed: Handed,
}

impl<L: CovenLiveQuery> LiveResults<L> {
    /// `query`'s results, reporting a panic around a run to `bugs`, its first
    /// value and each run's result on their way in `undelivered`, the changes
    /// of the store the query reads, until the reader that handles them asks
    /// again.
    pub fn new(query: L, bugs: BugSinkRef, undelivered: UndeliveredChanges) -> Self {
        let delivery = undelivered.read(query.waits());
        delivery.follows(query.marked());
        let first = Some(delivery.part());
        Self {
            held: Arc::new(Mutex::new(Held { query, unread: None })),
            bugs,
            delivery,
            first,
            handed: Handed::default(),
        }
    }

    /// The query's share of its store's changes.
    pub fn delivery(&self) -> &ReadDelivery {
        &self.delivery
    }

    /// The first result at once, then one each time a write or a new
    /// request changes the result; `None` once the query has ended, a run
    /// panicked outside the query, which goes to the bug sink, or the
    /// runtime shut down. For a reader that handles each result: asking
    /// again ends the part of the result the last call returned.
    pub async fn next(&mut self) -> Option<L::Event> {
        let result = self.next_counted().await?;
        Some(self.handed.hold(result))
    }

    /// [`Self::next`] for a reader that passes each result on to another:
    /// the result comes with its part, which this query keeps no hold on.
    pub async fn next_counted(&mut self) -> Option<Counted<L::Event>> {
        self.handed.asks_again();
        let result = self.answered().await;
        if result.is_none() {
            // The reader takes the end, and no save waits for a query that
            // answers nothing more.
            self.delivery.end();
        }
        // The result's own part takes over from that of the first value, and a
        // query that ended answers no first value.
        self.first = None;
        result
    }

    /// The next result, with its part.
    async fn answered(&mut self) -> Option<Counted<L::Event>> {
        loop {
            let changed = {
                // A poisoned lock ends the query (`Run::Poisoned`).
                let mut held = self.held.lock().ok()?;
                if let Some((event, taken)) = held.unread.take() {
                    return Some(Counted { value: event, count: Some(taken) });
                }
                if held.query.has_ended() {
                    return None;
                }
                held.query.changed()
            };
            changed.await;
            let held = Arc::clone(&self.held);
            let delivery = self.delivery.clone();
            let ran =
                coven::task::blocking_completing("live query run", self.bugs.clone(), move || {
                    let Ok(mut held) = held.lock() else {
                        return Ok(Run::Poisoned);
                    };
                    if held.unread.is_none() {
                        // Counted before the run, so the count starts before
                        // coven's count of the query ends.
                        let counted = delivery.part();
                        let run = delivery.begin_run();
                        let event = held.query.run_changed();
                        let part = run.finish(event.as_ref().map(L::revision));
                        held.unread = event.zip(part);
                        drop(counted);
                    }
                    Ok::<Run, coven::DbError>(Run::Ran)
                })
                .await;
            match ran {
                Ok(Ok(Run::Ran)) => {}
                Ok(Ok(Run::Poisoned)) => return None,
                // The closure returns no error of its own: a failed read is
                // the query's result.
                Ok(Err(_)) => return None,
                Err(TaskFailed::Panicked(bug)) => {
                    coven::task::report(self.bugs.as_ref(), &bug);
                    return None;
                }
                Err(TaskFailed::Shutdown(_)) => return None,
            }
        }
    }

    /// What `read` returns of the query, such as how often it has run.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn with<R>(&self, read: impl FnOnce(&L) -> R) -> R {
        read(&self.held.lock().expect("no run of the query panicked").query)
    }
}

impl<L: LiveQueryEvent> Drop for LiveResults<L> {
    fn drop(&mut self) {
        self.delivery.end();
    }
}

/// The rows of a live query's latest result, for a reader that computes a
/// value from them and from a source's latest value, such as how many bytes
/// of a file have gone. A failed result leaves no rows: the reader computes
/// nothing until the query reads again.
pub struct LatestRows<T> {
    results: LiveResults<coven::LiveQuery<T, crate::DbError>>,
    rows: Option<T>,
}

impl<T: Clone + PartialEq + Send + 'static> LatestRows<T> {
    /// The rows `results` reads, none until its first result.
    pub fn new(results: LiveResults<coven::LiveQuery<T, crate::DbError>>) -> Self {
        Self { results, rows: None }
    }

    /// Takes the query's next result: a good one replaces the rows, and a
    /// failed one drops them and answers its error. The answer comes with the
    /// result's part, as [`LiveResults::next_counted`] gives it.
    /// `None` once the query has ended. A reader that drops the call, as a
    /// `select!` does, loses no result.
    pub async fn next_counted(&mut self) -> Option<Counted<Result<(), crate::DbError>>> {
        let (result, count) = self.results.next_counted().await?.into_parts();
        let value = match result {
            Ok(rows) => {
                self.rows = Some(rows);
                Ok(())
            }
            Err(error) => {
                self.rows = None;
                Err(error)
            }
        };
        Some(Counted { value, count })
    }

    /// The rows of the query's latest result; `None` before the first result
    /// and after a failed one.
    pub fn rows(&self) -> Option<&T> {
        self.rows.as_ref()
    }
}

/// How a run on the blocking pool ended. A panic in coven's code around the
/// query's own run, which coven catches, poisons the lock that holds the
/// query. The query's state is then unknown, so [`LiveResults::next`] runs
/// it no more and returns `None`; the panic went to the bug sink.
enum Run {
    /// The query ran, or kept the result a reader had not taken yet.
    Ran,
    /// A panic poisoned the lock, and the query did not run.
    Poisoned,
}

#[cfg(test)]
#[path = "live_results_tests.rs"]
mod tests;
