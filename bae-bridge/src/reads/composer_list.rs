//! The composer list: its rows, pages, count, positions and jumps.

use crate::types::{
    BridgeComposerSortCriterion, BridgeComposerSortField, BridgeCountLabel, BridgeImageRef,
    BridgeSortDirection,
};
use bae_store::list_windows::OrderKey;
use bae_store::{exactly_one, DbError, ListPage, ListWindow, ReadContext, Store, WindowRead};

pub(super) mod list;
mod top_reads;
mod window_reads;
#[cfg(test)]
use list::composer_page_on;
use list::{
    composer_key_at_on, composer_page_read, composer_sort, composer_window_of,
    composer_window_read, composers_before_read, ComposerListLengthParams,
};

// Each artist the composer list shows, with how many works it is credited on,
// and its image's version.
coven::fragment!(
    ComposerRow { listed_id: sql, version: Option<String> }
    record BridgeComposerSummary {
        person_id,
        name,
        count_line: crate::types::BridgeCountLabel =
            crate::reads::composer_list::count_line(work_count)?,
        image: Option<crate::types::BridgeImageRef> =
            crate::reads::composer_list::image(person_id, version),
    },
    r#"
    SELECT listing.person_id AS listed_id, listing.work_count, artist.person_id, artist.name,
           image.version
    FROM @bae_views::fragments::ComposerListing AS listing
    JOIN @bae_records::records::browse_fragments::PersonRecord AS artist
      ON artist.person_id = listing.person_id
    LEFT JOIN @bae_records::records::files::PersonImageVersion AS image
           ON image.id = listing.person_id
"#
);

// The composer `artist`, as the composer list shows it; no row for an artist
// the list doesn't show.
coven::read!(
    ListedComposerById(artist: String),
    r#"
    SELECT shown.*
    FROM @crate::reads::composer_list::ComposerRow AS shown
    WHERE shown.listed_id = :artist
"#
);

/// The line under a composer's name: how many works it is credited on.
fn count_line(work_count: i64) -> Result<BridgeCountLabel, DbError> {
    Ok(bae_views::work_count_line(super::count_of(work_count)?))
}

/// The composer's image at the version its row read; `None` when it has none.
fn image(person_id: String, version: Option<String>) -> Option<BridgeImageRef> {
    bae_records::person_image_ref(&person_id, version)
}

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
    store.subscribe_row(ComposerListLengthParams {}).process(|row| super::count_of(row.entries))
}

/// Follow how many composers come before the row at a key; the caller changes
/// the key on the same query.
pub fn subscribe_composer_position(
    store: &Store,
    sort: &[BridgeComposerSortCriterion],
    initial: OrderKey,
) -> coven::ReconfigurableLiveQuery<OrderKey, u64, DbError> {
    let sort = composer_sort(sort);
    store
        .subscribe_reconfigurable(initial, move |key| composers_before_read(&sort, key))
        .process(|_, entries| super::count_of(exactly_one::<coven::ReadAs<i64>, _>(entries)?))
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
