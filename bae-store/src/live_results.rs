//! A coven live query that async code takes results from.
//!
//! A coven live query needs no runtime: its `changed()` future resolves once
//! a write changed what it read or a new request came, and `run_changed()`
//! runs it on the calling thread. An async app awaits `changed()` and runs
//! `run_changed()` on a blocking thread, so no thread waits while a write
//! leaves the result equal (coven's api.md, E4). [`LiveResults`] does
//! that for every async reader of a live query in bae.
//!
//! In debug builds, coven counts a live query that a write changed until
//! its run returns. From just before that run, the store's
//! [`UndeliveredChanges`] counts the result here, until the reader that
//! handles it asks for the next one, so a test that waits for both counts to
//! read zero waits until each change has reached the screen. A reader that
//! handles a result takes it with [`LiveResults::next`], and asks again only
//! after it handled it. A reader that passes a result on to another reader
//! takes it with [`LiveResults::next_counted`] and passes its part of the
//! count along ([`Counted`]), so that only the last reader, such as the one
//! the app calls, ends it.

use coven::task::{BugSinkRef, TaskFailed};
use std::future::Future;
#[cfg(debug_assertions)]
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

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
}

/// The query and a result its run produced after its reader stopped
/// waiting, which the next read returns.
struct Held<L: LiveQueryEvent> {
    query: L,
    unread: Option<(L::Event, Undelivered)>,
}

/// In debug builds, a store's count of the changes on their way to a screen
/// that coven does not count. It counts each run of the store's live queries
/// that has started and whose result the last reader of it has not yet
/// handled, which is until that reader asks again or ends: a run that
/// returned nothing new counts no more once it returns. It counts each new
/// request of a live query until the reader takes a result that answers it.
/// It also counts, from [`Self::start`], each change that bae has yet to
/// write until the write has committed, and each call of the app's until it
/// returns. The store reads it after coven's count of its undelivered live
/// queries (`Store::undelivered_live_queries`), since a run's part starts
/// before coven's count of its query ends. A release build counts nothing.
#[derive(Clone)]
pub struct UndeliveredChanges {
    #[cfg(debug_assertions)]
    count: Arc<AtomicUsize>,
    /// Wakes a test's wait when the count reaches zero.
    #[cfg(all(debug_assertions, any(test, feature = "test-utils")))]
    emptied: Arc<tokio::sync::Notify>,
}

impl UndeliveredChanges {
    /// A count of nothing, for a store to own and hand to each
    /// [`LiveResults`] over its queries.
    #[expect(clippy::new_without_default, reason = "a store makes its count on purpose")]
    pub fn new() -> Self {
        Self {
            #[cfg(debug_assertions)]
            count: Arc::new(AtomicUsize::new(0)),
            #[cfg(all(debug_assertions, any(test, feature = "test-utils")))]
            emptied: Arc::default(),
        }
    }

    /// How many changes are on their way.
    #[cfg(debug_assertions)]
    pub fn count(&self) -> usize {
        self.count.load(Ordering::SeqCst)
    }

    /// Resolves once nothing that this count holds is on its way. A test with
    /// no live query of its own waits for this before it reads a row.
    #[cfg(all(debug_assertions, any(test, feature = "test-utils")))]
    pub async fn none_left(&self) {
        loop {
            // Enabled before the read, so a part that drops between the read
            // and the wait still wakes it.
            let mut emptied = std::pin::pin!(self.emptied.notified());
            emptied.as_mut().enable();
            if self.count() == 0 {
                return;
            }
            emptied.await;
        }
    }

    /// One change's part of the count, from now until the part drops.
    pub fn start(&self) -> Undelivered {
        #[cfg(debug_assertions)]
        self.count.fetch_add(1, Ordering::SeqCst);
        Undelivered {
            #[cfg(debug_assertions)]
            count: Arc::clone(&self.count),
            #[cfg(all(debug_assertions, any(test, feature = "test-utils")))]
            emptied: Arc::clone(&self.emptied),
        }
    }
}

/// One change's part of its store's [`UndeliveredChanges`], from
/// [`UndeliveredChanges::start`] until it is dropped. A result that two
/// readers each pass on has one part for each, so the clone of a part counts
/// too.
#[derive(Debug)]
pub struct Undelivered {
    #[cfg(debug_assertions)]
    count: Arc<AtomicUsize>,
    #[cfg(all(debug_assertions, any(test, feature = "test-utils")))]
    emptied: Arc<tokio::sync::Notify>,
}

impl Clone for Undelivered {
    fn clone(&self) -> Self {
        #[cfg(debug_assertions)]
        self.count.fetch_add(1, Ordering::SeqCst);
        Self {
            #[cfg(debug_assertions)]
            count: Arc::clone(&self.count),
            #[cfg(all(debug_assertions, any(test, feature = "test-utils")))]
            emptied: Arc::clone(&self.emptied),
        }
    }
}

impl Drop for Undelivered {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        let _before = self.count.fetch_sub(1, Ordering::SeqCst);
        #[cfg(all(debug_assertions, any(test, feature = "test-utils")))]
        if _before == 1 {
            self.emptied.notify_waiters();
        }
    }
}

/// A value on its way to the reader that handles it, with the part of its
/// store's count that lasts until that reader asks for the next one. A value
/// that came from no live query's run, such as a transfer's progress, has
/// none.
pub struct Counted<T> {
    pub value: T,
    pub count: Option<Undelivered>,
}

impl<T> Counted<T> {
    /// `value`, which came from no live query's run.
    pub fn uncounted(value: T) -> Self {
        Self { value, count: None }
    }
}

/// What a reader keeps of the store's count for what it last took: the parts
/// of those values, until it asks for the next or ends.
#[derive(Default)]
pub struct Handed {
    held: Vec<Undelivered>,
    /// Whether the reader ended, so that it keeps no more.
    ended: bool,
}

impl Handed {
    /// The value of `counted`, whose part of the count the reader keeps.
    pub fn hold<T>(&mut self, counted: Counted<T>) -> T {
        self.hold_part(counted.count);
        counted.value
    }

    /// Keep `count`, a part of the count of what the reader takes now.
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
    /// The count of the store whose query this is, which each run's result
    /// is part of until the reader that handles it asks again.
    undelivered: UndeliveredChanges,
    /// The part of the count of the result [`Self::next`] last returned,
    /// until the reader asks again.
    handed: Handed,
}

impl<L: CovenLiveQuery> LiveResults<L> {
    /// `query`'s results, reporting a panic around a run to `bugs`, each
    /// run's result counted in `undelivered`, the count of the store the query
    /// reads, until the reader that handles it asks again.
    pub fn new(query: L, bugs: BugSinkRef, undelivered: UndeliveredChanges) -> Self {
        Self {
            held: Arc::new(Mutex::new(Held { query, unread: None })),
            bugs,
            undelivered,
            handed: Handed::default(),
        }
    }

    /// The first result at once, then one each time a write or a new
    /// request changes the result; `None` once the query has ended, a run
    /// panicked outside the query, which goes to the bug sink, or the
    /// runtime shut down. For a reader that handles each result: asking
    /// again ends the count of the result the last call returned.
    pub async fn next(&mut self) -> Option<L::Event> {
        let result = self.next_counted().await?;
        Some(self.handed.hold(result))
    }

    /// [`Self::next`] for a reader that passes each result on to another:
    /// the result comes with its part of the count, which this query keeps
    /// no hold on.
    pub async fn next_counted(&mut self) -> Option<Counted<L::Event>> {
        self.handed.asks_again();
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
            let undelivered = self.undelivered.clone();
            let ran =
                coven::task::blocking_completing("live query run", self.bugs.clone(), move || {
                    let Ok(mut held) = held.lock() else {
                        return Ok(Run::Poisoned);
                    };
                    if held.unread.is_none() {
                        // Counted before the run, so the count starts before
                        // coven's count of the query ends.
                        let counted = undelivered.start();
                        held.unread = held.query.run_changed().map(|event| (event, counted));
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
