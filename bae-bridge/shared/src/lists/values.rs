//! What any list reads and delivers to its screen beside its view: the rows
//! of a window or page and the position of a key. Each list names its own
//! rows' type `R`.

use bae_store::list_windows::OrderKey;
use bae_store::live_query::{LiveQueryError, LiveRead, LiveRequest};
use bae_store::live_results::{Counted, ReadDelivery};
use bae_store::{ListWindow, WindowRead};

/// One delivery of a list's window: the request it answers, its rows, and
/// each row's key, in the same order.
#[derive(Debug, Clone)]
pub struct ListWindowValue<R> {
    pub window: ListWindow,
    pub rows: R,
    pub keys: Vec<OrderKey>,
}

impl<R> ListWindowValue<R> {
    /// Build the value from `read`, with its rows in the variant of `R` that
    /// `rows` returns.
    pub fn of<Row>(read: WindowRead<Row>, rows: impl FnOnce(Vec<Row>) -> R) -> Self {
        let WindowRead { window, rows: keyed } = read;
        let (read_rows, keys) = keyed.into_iter().unzip();
        Self { window, rows: rows(read_rows), keys }
    }
}

/// A window of a list read live: the list's view moves the window on the
/// same live query, and each read answers the window last set.
pub type LiveListWindow<R> = LiveRead<ListWindow, ListWindowValue<R>>;

/// The request of a window whose read also marks among its rows what the
/// screen asks for, `marks`.
#[derive(Debug, Clone, PartialEq)]
pub struct MarkedWindow<M> {
    pub window: ListWindow,
    pub marks: M,
}

/// A read for another window, or with other marks, answers about something
/// the reader no longer asks for.
impl<M: Clone + PartialEq + Send + Sync + 'static> LiveRequest for MarkedWindow<M> {
    fn still_answers(&self, current: &Self) -> bool {
        self == current
    }
}

/// A window that marks rows, read live as [`LiveListWindow`] is.
pub type LiveMarkedListWindow<R, M> = LiveRead<MarkedWindow<M>, ListWindowValue<R>>;

/// A list's window as its view reads it: the view moves it, and tells a
/// window that marks rows what the screen asks it to mark, `M`.
pub enum ViewedWindow<R, M> {
    /// The window of a list that marks no row.
    Unmarked(LiveListWindow<R>),
    Marking(LiveMarkedListWindow<R, M>),
}

impl<R: Send + 'static, M: Clone + PartialEq + Send + Sync + 'static> ViewedWindow<R, M> {
    /// Read `window` with `marks` from now on.
    pub fn set(&self, window: ListWindow, marks: &M) -> Result<(), LiveQueryError> {
        match self {
            Self::Unmarked(read) => read.set(window)?,
            Self::Marking(read) => read.set(MarkedWindow { window, marks: marks.clone() })?,
        };
        Ok(())
    }

    /// The read's share of its store's changes.
    pub fn delivery(&self) -> &ReadDelivery {
        match self {
            Self::Unmarked(read) => read.delivery(),
            Self::Marking(read) => read.delivery(),
        }
    }

    /// The next value of the window last set, with its part of the store's
    /// count.
    pub async fn next_counted(&self) -> Counted<Result<ListWindowValue<R>, LiveQueryError>> {
        match self {
            Self::Unmarked(read) => read.next_counted().await,
            Self::Marking(read) => read.next_counted().await,
        }
    }

    /// Stop reading.
    pub async fn cancel(&self) {
        match self {
            Self::Unmarked(read) => read.cancel().await,
            Self::Marking(read) => read.cancel().await,
        }
    }
}

/// How many rows of a list come before a row, and before the row's group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RowsBefore {
    /// The rows before the row.
    pub row: u64,
    /// The rows before the row's group: 0 in a list with no groups, which is
    /// one group.
    pub group: u64,
}

/// Where a key sits in a list.
#[derive(Debug, Clone, PartialEq)]
pub struct ListPosition {
    pub key: OrderKey,
    pub before: RowsBefore,
}

impl ListPosition {
    /// The position of `key` in a list with no groups, after `row` rows.
    pub fn ungrouped(key: OrderKey, row: u64) -> Self {
        Self { key, before: RowsBefore { row, group: 0 } }
    }
}

/// The position of a key read live: the caller changes the key on the same
/// live query, and each read answers the key last set.
pub type LiveListPosition = LiveRead<OrderKey, ListPosition>;
