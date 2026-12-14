//! The library's live queries that each area's lists use.

use std::future::Future;

use bae_store::list_windows::OrderKey;
use bae_store::live_query::LiveValues;
use bae_store::{DbError, ListWindow};

use super::values::{ListPosition, ListWindowValue, LiveListPosition, LiveListWindow};
use super::view::{ListReads, ListView, ListViewHandle, Visible};

/// Follow a list's count when each row represents one item.
pub fn list_row_count<Count: Clone + PartialEq + Send + Sync + 'static>(
    manager: &bae_app_base::LibraryManager,
    query: coven::LiveQuery<u64, DbError>,
    make_count: fn(u64, u64) -> Count,
) -> LiveValues<Count> {
    manager.values_until_closed(query.process(move |rows| Ok(make_count(rows, rows))))
}

/// The reads one list's view opens: `window` opens its live window, from
/// `services`; `position` opens the live position of a key; and `key_at`
/// reads the key at a position once.
pub fn list_reads<Services, Rows, KeyAt>(
    services: &Services,
    window: impl Fn(&Services, ListWindow) -> LiveListWindow<Rows> + Send + Sync + 'static,
    position: impl Fn(&Services, OrderKey) -> LiveListPosition + Send + Sync + 'static,
    key_at: impl Fn(Services, u64) -> KeyAt + Send + Sync + 'static,
) -> ListReads<Rows>
where
    Services: Clone + Send + Sync + 'static,
    KeyAt: Future<Output = Result<Option<OrderKey>, DbError>> + Send + 'static,
{
    let (for_window, for_position, for_key) =
        (services.clone(), services.clone(), services.clone());
    ListReads {
        window: Box::new(move |request| window(&for_window, request)),
        position: Box::new(move |key| position(&for_position, key)),
        key_at: Box::new(move |at| {
            let read = key_at(for_key.clone(), at);
            Box::pin(
                async move { read.await.map_err(bae_store::live_query::LiveQueryError::Query) },
            )
        }),
    }
}

/// Open the view of the list `reads` reads, with the rows `visible` on
/// screen: the view runs as a task of the library's, and the screen holds
/// the handle it returns. The view ends when the handle is cancelled or
/// dropped, or the library closes; its handle then answers that it was
/// cancelled. A library that has closed starts no view, and a view whose
/// task panics ends, the panic reported as a bug.
pub fn open_list_view<Row>(
    manager: &bae_app_base::LibraryManager,
    reads: ListReads<Row>,
    visible: Visible,
) -> ListViewHandle<Row>
where
    Row: Clone + PartialEq + Send + Sync + 'static,
{
    let stop = bae_app_base::CancellationToken::new();
    let changes = manager.undelivered_changes();
    let (handle, run) = ListView::open(reads, visible, stop.clone(), changes);
    let on_panic = {
        let stop = stop.clone();
        move |_reported: bae_util::task_failure::Bug| stop.cancel()
    };
    // The only failure is a library that has closed, which starts
    // nothing.
    if manager.spawn_stoppable_task("list view", stop, run, on_panic).is_err() {
        handle.cancel();
    }
    handle
}

/// One window of a list, as its first value at once, then one for each
/// write at or before its last row and one each time the list's view moves
/// it.
pub fn list_window<Row: Clone + PartialEq + Send + 'static, Rows: Send + 'static>(
    manager: &bae_app_base::LibraryManager,
    query: coven::ReconfigurableLiveQuery<
        bae_store::ListWindow,
        bae_store::WindowRead<Row>,
        bae_store::DbError,
    >,
    resolve: fn(bae_store::WindowRead<Row>) -> ListWindowValue<Rows>,
) -> LiveListWindow<Rows> {
    LiveListWindow::new(manager.until_closed(query), move |_read, window| Some(resolve(window)))
}

/// How many rows of a list come before the row at a key, as one live query
/// whose key the caller changes without a new subscription.
pub fn list_position(
    manager: &bae_app_base::LibraryManager,
    query: coven::ReconfigurableLiveQuery<
        bae_store::list_windows::OrderKey,
        u64,
        bae_store::DbError,
    >,
) -> LiveListPosition {
    LiveListPosition::new(manager.until_closed(query), |read, rows_before| {
        Some(ListPosition { key: read.request.clone(), rows_before })
    })
}
