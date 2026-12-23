//! In debug builds, a store's count of what is on its way to a screen that
//! coven's handle does not count, in the kinds of spec §11.5.
//!
//! A part is core's own, or one live read's. A live read is core's until
//! [`ReadTally::hand_to_app`] makes it a screen read. All of a read's parts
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
pub(super) struct Counts {
    tally: AtomicUsize,
    /// Wakes a test's wait when no part is left.
    #[cfg(any(test, feature = "test-utils"))]
    emptied: tokio::sync::Notify,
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
        if self.parts() == 0 {
            self.emptied.notify_waiters();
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

pub(super) struct Holder {
    counts: Arc<Counts>,
    holding: Mutex<Holding>,
}

impl Holder {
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

/// A store's count of the parts on their way to a screen, and of the marked
/// queries whose reader waits. It counts each run of the store's live queries
/// and its result, each first value and each new request of a live query until
/// the reader has handled its answer, and each change that bae has yet to
/// write and each call of the app's until it returns. A release build counts
/// nothing.
#[derive(Clone)]
pub(super) struct Tally(Arc<Counts>);

impl Tally {
    pub(super) fn new() -> Self {
        Self(Arc::default())
    }

    /// How many parts there are, of every kind.
    pub(super) fn count(&self) -> usize {
        self.0.parts()
    }

    /// Core's own parts, those of the screen reads the app pulls, and the
    /// marked queries whose reader waits.
    pub(super) fn core_works(&self) -> usize {
        let tally = self.0.tally.load(Ordering::SeqCst);
        of_column(tally, Column::Working) + of_column(tally, Column::Marked)
    }

    /// Resolves once no part is left.
    #[cfg(any(test, feature = "test-utils"))]
    pub(super) async fn none_left(&self) {
        loop {
            // Enabled before the read, so a part that drops between the read
            // and the wait still wakes it.
            let mut emptied = std::pin::pin!(self.0.emptied.notified());
            emptied.as_mut().enable();
            if self.count() == 0 {
                return;
            }
            emptied.await;
        }
    }

    /// One change of core's own.
    pub(super) fn core_part(&self) -> TallyPart {
        TallyPart::cores(&self.0)
    }

    /// The count of one live read, whose query coven counts as `waits` says.
    pub(super) fn read(&self, waits: Option<coven::ReaderWaits>) -> ReadTally {
        let holder = Arc::new(Holder {
            counts: Arc::clone(&self.0),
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
        ReadTally(holder)
    }
}

/// One live read's part of its store's [`Tally`].
pub(super) struct ReadTally(Arc<Holder>);

impl ReadTally {
    /// One change's part of the read's count.
    pub(super) fn part(&self) -> TallyPart {
        TallyPart::of(&self.0)
    }

    /// From now on the read is a screen read.
    pub(super) fn hand_to_app(&self) {
        self.0.change(|holding| holding.screen_read = true);
    }

    /// A pull of the app's begins.
    pub(super) fn pull(&self) -> ScreenPull {
        self.0.change(|holding| holding.pulls += 1);
        ScreenPull(Arc::clone(&self.0))
    }
}

/// One pull of a screen read by the app, from
/// [`ReadDelivery::pull`](super::ReadDelivery::pull).
#[must_use = "the pull ends when the guard drops"]
pub struct ScreenPull(Arc<Holder>);

impl Drop for ScreenPull {
    fn drop(&mut self) {
        self.0.change(|holding| holding.pulls -= 1);
    }
}

/// One part as the tally counts it, from its making until it is dropped.
pub(super) enum TallyPart {
    /// Core's own, which never waits for the app.
    Cores(Arc<Counts>),
    /// One live read's.
    Read(Arc<Holder>),
}

impl TallyPart {
    fn cores(counts: &Arc<Counts>) -> Self {
        counts.move_parts((Column::Working, 0), (Column::Working, 1));
        Self::Cores(Arc::clone(counts))
    }

    fn of(holder: &Arc<Holder>) -> Self {
        holder.change(|holding| holding.parts += 1);
        Self::Read(Arc::clone(holder))
    }
}

impl Clone for TallyPart {
    fn clone(&self) -> Self {
        match self {
            Self::Cores(counts) => Self::cores(counts),
            Self::Read(holder) => Self::of(holder),
        }
    }
}

impl Drop for TallyPart {
    fn drop(&mut self) {
        match self {
            Self::Cores(counts) => counts.move_parts((Column::Working, 1), (Column::Working, 0)),
            Self::Read(holder) => holder.change(|holding| holding.parts -= 1),
        }
    }
}
