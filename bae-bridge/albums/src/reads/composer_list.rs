//! The composer list: its rows, pages, count, positions and jumps.

use crate::types::{BridgeComposerSortCriterion, BridgeComposerSortField};
use bae_bridge_shared::reads::person_rows::ComposerRow;
use bae_bridge_shared::{BridgeComposerSummary, BridgeSortDirection};
use bae_store::list_windows::OrderKey;
use bae_store::query::to_u64;
use bae_store::{DbError, ListPage, ListWindow, ReadContext, Store, WindowRead};

pub(super) mod list;
mod place_reads;
mod window_reads;
#[cfg(test)]
use list::composer_page_on;
use list::{
    composer_key_at_on, composer_page_read, composer_sort, composer_window_of,
    composer_window_read, ComposerListLengthParams,
};

// The composer `artist`, as the composer list shows it; no row for an artist
// the list doesn't show.
coven::read!(
    ListedComposerById(artist: String),
    r#"
    SELECT shown.*
    FROM @bae_bridge_shared::reads::person_rows::ComposerRow AS shown
    WHERE shown.listed_id = :artist
"#
);

/// Follow one window of the composer list under `sort`: the rows from a key of
/// its order on.
pub fn subscribe_composer_window(
    store: &Store,
    sort: &[BridgeComposerSortCriterion],
    initial: ListWindow,
) -> coven::ReconfigurableLiveQuery<ListWindow, WindowRead<BridgeComposerSummary>, DbError> {
    let sort = composer_sort(sort);
    store
        .subscribe_reconfigurable(initial, move |window| composer_window_read(&sort, window))
        .process(composer_window_of)
}

/// Follow one page of the composer list under `sort`: the composers at the
/// page's places as each write leaves them.
pub fn subscribe_composer_page(
    store: &Store,
    sort: &[BridgeComposerSortCriterion],
    page: ListPage,
) -> coven::LiveQuery<Vec<BridgeComposerSummary>, DbError> {
    let sort = composer_sort(sort);
    store
        .subscribe(composer_page_read(&sort, page))
        .process(|rows| Ok(rows.into_iter().map(ComposerRow::record).collect::<Result<_, _>>()?))
}

/// Follow how many composers the list has. The count runs as a separate query
/// from the windows, because every composer added or removed changes it.
pub fn subscribe_composer_count(store: &Store) -> coven::LiveQuery<u64, DbError> {
    store.subscribe_row(ComposerListLengthParams {}).process(|row| to_u64(row.entries, "a count"))
}

/// The key of the composer at `position`, or of the last one when the list
/// ends before it; `None` for an empty list.
pub async fn composer_key_at(
    store: &Store,
    sort: &[BridgeComposerSortCriterion],
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let sort = composer_sort(sort);
    store.read(move |sql| composer_key_at_on(&sql, &sort, position)).await
}

/// The composer `person_id` as a media browser's item shows it, read once;
/// `None` when the composer list doesn't show it.
pub async fn find_composer_item(
    store: &Store,
    person_id: &str,
) -> Result<Option<BridgeComposerSummary>, DbError> {
    let statement = ListedComposerByIdParams { artist: person_id.to_string() };
    store
        .read(move |sql| {
            Ok(bae_store::statement_optional(&sql, &statement)?
                .map(|row| row.shown.record())
                .transpose()?)
        })
        .await
}

#[cfg(test)]
#[path = "composer_list_tests.rs"]
mod tests;
