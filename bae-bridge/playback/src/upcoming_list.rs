//! The list of the context lane's tracks after the playing one, in the lane's
//! order or its shuffled order: its view, its window and its count.

use bae_app_base::OpenLibrary;
use bae_bridge_shared::lists::reads::{list_reads, list_row_count, list_window};
use bae_bridge_shared::lists::{values, view};
use bae_store::live_query::LiveValues;
use bae_store::ListWindow;

use crate::reads::upcoming as reads;
use crate::BridgeQueueEntry;

/// What the upcoming list's window gives its view beside the rows' position.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Rows {
    /// The play that filled what's playing from, as
    /// [`reads::UpcomingWindow::play`].
    pub(crate) play: Option<i64>,
    pub(crate) entries: Vec<BridgeQueueEntry>,
}

/// The reads of the upcoming list, in the context lane's order, or in its
/// shuffled order when `shuffled` is true.
pub(crate) fn upcoming_list(library: &OpenLibrary, shuffled: bool) -> view::ListReads<Rows> {
    list_reads(
        library,
        move |library, window| upcoming_window(library, shuffled, window),
        move |library, position| async move {
            reads::upcoming_key_at(library.store(), shuffled, position).await
        },
    )
}

/// One window of the tracks after the playing one, a range of the context
/// lane's position order, or of its shuffled order when `shuffled` is true.
/// Coven reruns it when a write adds, removes or moves a track in the range or
/// before it, and when the playing track changes.
fn upcoming_window(
    library: &OpenLibrary,
    shuffled: bool,
    window: ListWindow,
) -> values::LiveListWindow<Rows> {
    list_window(
        library.manager(),
        reads::subscribe_upcoming_window(library.store(), shuffled, window),
        |reads::UpcomingWindow { play, read }| {
            values::ListWindowValue::of(read, |entries| Rows { play, entries })
        },
    )
}

/// How many tracks come after the playing one.
pub(crate) fn upcoming_count(library: &OpenLibrary, shuffled: bool) -> LiveValues<u64> {
    list_row_count(
        library.manager(),
        reads::subscribe_upcoming_count(library.store(), shuffled),
        |rows, _items| rows,
    )
}

#[cfg(test)]
#[path = "upcoming_list_tests.rs"]
mod tests;
