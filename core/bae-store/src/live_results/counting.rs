//! In debug builds, a store's count of what is on its way to a screen that
//! coven's handle does not count, in the kinds of spec §11.5.
//!
//! A part is core's own, or one live read's. A live read is core's until
//! [`ReadCount::hand_to_app`] makes it a screen read. All of a read's parts
//! change kind together, when the read is handed to the app and as each of
//! the app's pulls begins and ends: they are core's work while the read is
//! core's or the app pulls it, and wait for the app's turn otherwise.
//!
//! A read of a live query also tells coven when the query's reader waits, so
//! that coven counts the query in this count while a write has marked it: a
//! core read from the read's creation, a screen read while the app pulls it.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

/// The numbers the tally keeps.
#[derive(Clone, Copy)]
enum Column {
    /// The parts of core's work: core's own, and those of screen reads the
    /// app pulls.
    Working,
    /// The marked queries whose reader waits, which coven counts.
    Marked,
    /// The parts that wait for the app's turn.
    AppsTurn,
}

/// The bits of the tally that each column has, so that one atomic operation
/// moves parts between columns and one load reads them all as they stand.
const COLUMN_BITS: u32 = 21;
const _: () = assert!(usize::BITS >= 3 * COLUMN_BITS, "the tally's three columns need 64 bits");

/// `count` in `column` of the tally.
fn in_column(column: Column, count: usize) -> usize {
    count << (column as u32 * COLUMN_BITS)
}

/// The number `column` holds in `tally`.
fn of_column(tally: usize, column: Column) -> usize {
    (tally >> (column as u32 * COLUMN_BITS)) & ((1 << COLUMN_BITS) - 1)
}

#[derive(Default)]
struct Counts {
    tally: AtomicUsize,
    /// Wakes a test when a counted part changes.
    #[cfg(any(test, feature = "test-utils"))]
    changed: tokio::sync::Notify,
}

impl Counts {
    /// How many parts there are, of every kind.
    fn parts(&self) -> usize {
        let tally = self.tally.load(Ordering::SeqCst);
        of_column(tally, Column::Working) + of_column(tally, Column::AppsTurn)
    }

    /// `had` parts in the column `was` are now `has` parts in the column `is`.
    fn move_parts(&self, (was, had): (Column, usize), (is, has): (Column, usize)) {
        let change = in_column(is, has).wrapping_sub(in_column(was, had));
        self.tally.fetch_add(change, Ordering::SeqCst);
        #[cfg(any(test, feature = "test-utils"))]
        if change != 0 {
            self.changed.notify_waiters();
        }
    }
}

/// The count that coven counts a store's marked queries in while their readers
/// wait. coven calls it under a lock of its own, and each call is one atomic
/// operation.
struct MarkedQueries(Arc<Counts>);

impl coven::WaitedCount for MarkedQueries {
    fn add_one(&self) {
        self.0.tally.fetch_add(in_column(Column::Marked, 1), Ordering::SeqCst);
    }

    fn remove_one(&self) {
        self.0.tally.fetch_sub(in_column(Column::Marked, 1), Ordering::SeqCst);
        #[cfg(any(test, feature = "test-utils"))]
        self.0.changed.notify_waiters();
    }
}

/// What one live read's share has.
struct Holding {
    /// Whether the app pulls the read, which it does from the time the read
    /// is handed to it.
    screen_read: bool,
    /// How many parts it holds.
    parts: usize,
    /// How many pulls of the app's are under way.
    pulls: usize,
    /// Where coven hears that the read's query has a reader waiting; `None`
    /// for a read with no live query.
    waits: Option<coven::ReaderWaits>,
    /// The reader waits while this exists.
    waiting: Option<coven::Waiting>,
}

impl Holding {
    /// Whether the read's parts are core's work rather than the app's turn.
    fn is_core_work(&self) -> bool {
        !self.screen_read || self.pulls > 0
    }

    /// The column its parts are in.
    fn column(&self) -> Column {
        if self.is_core_work() {
            Column::Working
        } else {
            Column::AppsTurn
        }
    }
}

struct Holder {
    counts: Arc<Counts>,
    holding: Mutex<Holding>,
}

impl Holder {
    fn new(counts: Arc<Counts>, waits: Option<coven::ReaderWaits>) -> Arc<Self> {
        let holder = Arc::new(Self {
            counts,
            holding: Mutex::new(Holding {
                screen_read: false,
                parts: 0,
                pulls: 0,
                waits,
                waiting: None,
            }),
        });
        // A core read's reader waits from the start.
        holder.change(|_| {});
        holder
    }

    /// Make `edit` to what this holds, then count its parts in the column
    /// their kind now is in, and have its reader wait while they are core's
    /// work.
    fn change(&self, edit: impl FnOnce(&mut Holding)) {
        // Each change under this lock sets numbers and a guard, so a poisoned
        // one says nothing about them, and the drops that take it must not
        // panic.
        let mut holding = self.holding.lock().unwrap_or_else(PoisonError::into_inner);
        let before = (holding.column(), holding.parts);
        edit(&mut holding);
        let after = (holding.column(), holding.parts);
        if !holding.is_core_work() {
            holding.waiting = None;
        } else if holding.waiting.is_none() {
            let counted_in = MarkedQueries(Arc::clone(&self.counts));
            holding.waiting = holding.waits.as_ref().map(|waits| waits.start(counted_in));
        }
        self.counts.move_parts(before, after);
    }
}

/// A store's count of the changes on their way to a screen that coven's handle
/// does not count, and of the marked queries whose reader waits. It counts
/// each run of the store's live queries and its result, each first value and
/// each new request of a live query until the reader has handled its answer,
/// and, from [`Self::start`], each change that bae has yet to write and each
/// call of the app's until it returns. A release build counts nothing.
#[derive(Clone)]
pub struct UndeliveredChanges {
    counts: Arc<Counts>,
}

impl UndeliveredChanges {
    /// A count of nothing, for a store to own and hand to each
    /// [`LiveResults`](super::LiveResults) over its queries.
    #[expect(clippy::new_without_default, reason = "a store makes its count on purpose")]
    pub fn new() -> Self {
        Self { counts: Arc::default() }
    }

    /// How many parts there are, of every kind. coven's handle counts the
    /// marked queries itself, so they are not among these.
    pub fn count(&self) -> usize {
        self.counts.parts()
    }

    /// How much core still works on that will change what the app sees
    /// without the app doing anything: core's own parts, those of the screen
    /// reads the app pulls, and the marked queries whose reader waits.
    pub fn core_works(&self) -> usize {
        let tally = self.counts.tally.load(Ordering::SeqCst);
        of_column(tally, Column::Working) + of_column(tally, Column::Marked)
    }

    /// Resolves once nothing that this count holds is on its way. A test with
    /// no live query of its own waits for this before it reads a row.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn none_left(&self) {
        self.wait_until(|| self.count() == 0).await;
    }

    #[cfg(any(test, feature = "test-utils"))]
    pub(crate) async fn wait_until(&self, ready: impl Fn() -> bool) {
        loop {
            let mut changed = std::pin::pin!(self.counts.changed.notified());
            changed.as_mut().enable();
            if ready() {
                return;
            }
            changed.await;
        }
    }

    /// One change's part of the count as core's own, from now until the part
    /// drops.
    pub fn start(&self) -> Undelivered {
        Undelivered::cores(&self.counts)
    }

    /// The share of one live read, whose query coven counts as `waits` says;
    /// `None` for a read with no live query. The read is core's until
    /// [`ReadCount::hand_to_app`].
    pub fn read(&self, waits: Option<coven::ReaderWaits>) -> ReadCount {
        ReadCount(Holder::new(Arc::clone(&self.counts), waits))
    }
}

/// One live read's share of its store's [`UndeliveredChanges`].
#[derive(Clone)]
pub struct ReadCount(Arc<Holder>);

impl ReadCount {
    /// One change's part of the read's share, from now until the part drops.
    pub fn part(&self) -> Undelivered {
        Undelivered::of(&self.0)
    }

    /// The app pulls this read: from now on it is a screen read, whose parts
    /// and marked query wait for the app's turn while no pull is under way.
    pub fn hand_to_app(&self) {
        self.0.change(|holding| holding.screen_read = true);
    }

    /// A pull of the app's begins, and lasts until the returned guard drops.
    pub fn pull(&self) -> ScreenPull {
        self.0.change(|holding| holding.pulls += 1);
        ScreenPull(Arc::clone(&self.0))
    }
}

/// One pull of a screen read by the app, from [`ReadCount::pull`].
#[must_use = "the pull ends when the guard drops"]
pub struct ScreenPull(Arc<Holder>);

impl Drop for ScreenPull {
    fn drop(&mut self) {
        self.0.change(|holding| holding.pulls -= 1);
    }
}

/// One change's part of its store's [`UndeliveredChanges`], from its making
/// until it is dropped. A result that two readers each pass on has one part
/// for each, so the clone of a part counts too.
pub struct Undelivered(Part);

enum Part {
    /// Core's own, which never waits for the app.
    Cores(Arc<Counts>),
    /// One live read's.
    Read(Arc<Holder>),
}

impl Undelivered {
    fn cores(counts: &Arc<Counts>) -> Self {
        counts.move_parts((Column::Working, 0), (Column::Working, 1));
        Self(Part::Cores(Arc::clone(counts)))
    }

    fn of(holder: &Arc<Holder>) -> Self {
        holder.change(|holding| holding.parts += 1);
        Self(Part::Read(Arc::clone(holder)))
    }
}

impl std::fmt::Debug for Undelivered {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Undelivered")
    }
}

impl Clone for Undelivered {
    fn clone(&self) -> Self {
        match &self.0 {
            Part::Cores(counts) => Self::cores(counts),
            Part::Read(holder) => Self::of(holder),
        }
    }
}

impl Drop for Undelivered {
    fn drop(&mut self) {
        match &self.0 {
            Part::Cores(counts) => counts.move_parts((Column::Working, 1), (Column::Working, 0)),
            Part::Read(holder) => holder.change(|holding| holding.parts -= 1),
        }
    }
}
