//! What any list reads and delivers to its screen beside its view: the rows
//! of a window or page and the position of a key. Each list names its own
//! rows' type `R`.

use bae_store::list_windows::OrderKey;
use bae_store::live_query::LiveRead;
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

/// Where a key sits in a list: how many rows come before it.
#[derive(Debug, Clone, PartialEq)]
pub struct ListPosition {
    pub key: OrderKey,
    pub rows_before: u64,
}

/// The position of a key read live: the caller changes the key on the same
/// live query, and each read answers the key last set.
pub type LiveListPosition = LiveRead<OrderKey, ListPosition>;
