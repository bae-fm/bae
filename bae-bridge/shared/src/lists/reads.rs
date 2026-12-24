//! The library's live queries that each area's lists use.

use std::future::Future;

use bae_store::list_windows::OrderKey;
use bae_store::live_query::{LiveRead, LiveRequest, LiveValues};
use bae_store::{DbError, ListWindow};

use super::values::{
    ListPosition, ListWindowValue, LiveListPosition, LiveListWindow, LiveMarkedListWindow,
    RowsBefore, ViewedWindow,
};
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
/// reads the key at a position once. The list marks no row, so its window
/// ignores the screen's marks.
pub fn list_reads<Services, Rows, Marks, KeyAt>(
    services: &Services,
    window: impl Fn(&Services, ListWindow) -> LiveListWindow<Rows> + Send + Sync + 'static,
    position: impl Fn(&Services, OrderKey) -> LiveListPosition + Send + Sync + 'static,
    key_at: impl Fn(Services, u64) -> KeyAt + Send + Sync + 'static,
) -> ListReads<Rows, Marks>
where
    Services: Clone + Send + Sync + 'static,
    KeyAt: Future<Output = Result<Option<OrderKey>, DbError>> + Send + 'static,
{
    let for_window = services.clone();
    reads_of(
        services,
        move |request, _marks| ViewedWindow::Unmarked(window(&for_window, request)),
        position,
        key_at,
    )
}

/// [`list_reads`] for a list whose `window` also takes what the screen marks
/// among its rows.
pub fn marking_list_reads<Services, Rows, Marks, KeyAt>(
    services: &Services,
    window: impl Fn(&Services, ListWindow, &Marks) -> LiveMarkedListWindow<Rows, Marks>
        + Send
        + Sync
        + 'static,
    position: impl Fn(&Services, OrderKey) -> LiveListPosition + Send + Sync + 'static,
    key_at: impl Fn(Services, u64) -> KeyAt + Send + Sync + 'static,
) -> ListReads<Rows, Marks>
where
    Services: Clone + Send + Sync + 'static,
    KeyAt: Future<Output = Result<Option<OrderKey>, DbError>> + Send + 'static,
{
    let for_window = services.clone();
    reads_of(
        services,
        move |request, marks| ViewedWindow::Marking(window(&for_window, request, marks)),
        position,
        key_at,
    )
}

/// The reads of a list whose view opens `window`, with its position and key
/// reads from `services`.
fn reads_of<Services, Rows, Marks, KeyAt>(
    services: &Services,
    window: impl Fn(ListWindow, &Marks) -> ViewedWindow<Rows, Marks> + Send + Sync + 'static,
    position: impl Fn(&Services, OrderKey) -> LiveListPosition + Send + Sync + 'static,
    key_at: impl Fn(Services, u64) -> KeyAt + Send + Sync + 'static,
) -> ListReads<Rows, Marks>
where
    Services: Clone + Send + Sync + 'static,
    KeyAt: Future<Output = Result<Option<OrderKey>, DbError>> + Send + 'static,
{
    let (for_position, for_key) = (services.clone(), services.clone());
    ListReads {
        window: Box::new(window),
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
pub fn open_list_view<Row, Marks>(
    manager: &bae_app_base::LibraryManager,
    reads: ListReads<Row, Marks>,
    visible: Visible,
) -> ListViewHandle<Row, Marks>
where
    Row: Clone + PartialEq + Send + Sync + 'static,
    Marks: Clone + Default + PartialEq + Send + Sync + 'static,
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
/// it or marks other rows: each `Request` of `query`, the window with what it
/// marks, whose read `resolve` makes the window's value of.
pub fn list_window<Request, Read, Rows>(
    manager: &bae_app_base::LibraryManager,
    query: coven::ReconfigurableLiveQuery<Request, Read, bae_store::DbError>,
    resolve: fn(Read) -> ListWindowValue<Rows>,
) -> LiveRead<Request, ListWindowValue<Rows>>
where
    Request: LiveRequest,
    Read: Clone + PartialEq + Send + 'static,
    Rows: Send + 'static,
{
    LiveRead::new(manager.until_closed(query), move |_read, window| Some(resolve(window)))
}

/// [`grouped_list_position`] for a list with no groups.
pub fn list_position(
    manager: &bae_app_base::LibraryManager,
    query: coven::ReconfigurableLiveQuery<
        bae_store::list_windows::OrderKey,
        u64,
        bae_store::DbError,
    >,
) -> LiveListPosition {
    LiveListPosition::new(manager.until_closed(query), |read, row| {
        Some(ListPosition { key: read.request.clone(), before: RowsBefore { row, group: 0 } })
    })
}

/// How many rows of a list come before the row at a key and before that row's
/// group, as one live query whose key the caller changes without a new
/// subscription.
pub fn grouped_list_position(
    manager: &bae_app_base::LibraryManager,
    query: coven::ReconfigurableLiveQuery<
        bae_store::list_windows::OrderKey,
        RowsBefore,
        bae_store::DbError,
    >,
) -> LiveListPosition {
    LiveListPosition::new(manager.until_closed(query), |read, before| {
        Some(ListPosition { key: read.request.clone(), before })
    })
}
