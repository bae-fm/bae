//! The artist list: its rows, count, positions and jumps.

use crate::types::{BridgeArtistSortCriterion, BridgeArtistSortField};
use bae_bridge_shared::{BridgeCountLabel, BridgeSortDirection};
use bae_store::list_windows::OrderKey;
use bae_store::query::to_u64;
use bae_store::{exactly_one, DbError, ListWindow, ReadContext, Store, WindowRead};

pub(super) mod list;
#[cfg(test)]
use list::artist_window_on;
use list::{
    artist_key_at_on, artist_sort, artist_window_of, artist_window_read, artists_before_read,
    ArtistListLengthParams,
};

// Each artist the artist list shows, with its count of the albums whose
// credits show it, and its image's version.
coven::fragment!(
    ArtistRow { listed_id: sql, version: Option<String> }
    record BridgeArtistSummary {
        person_id,
        name,
        count_line: bae_bridge_shared::BridgeCountLabel =
            crate::reads::artist_list::count_line(album_count)?,
        image: Option<bae_bridge_shared::BridgeImageRef> =
            bae_bridge_shared::reads::person_image(person_id, version),
    },
    r#"
    SELECT listing.person_id AS listed_id, listing.album_count, artist.person_id, artist.name,
           image.version
    FROM @bae_views::fragments::ArtistListing AS listing
    JOIN @bae_records::records::browse_fragments::PersonRecord AS artist
      ON artist.person_id = listing.person_id
    LEFT JOIN @bae_records::records::files::PersonImageVersion AS image
           ON image.id = listing.person_id
"#
);

/// The line under an artist's name: how many albums credit the artist.
fn count_line(album_count: i64) -> Result<BridgeCountLabel, DbError> {
    Ok(bae_views::album_count_line(to_u64(album_count, "a count")?))
}

/// Follow one window of the artist list under `sort`: the rows from a key of
/// its order on.
pub fn subscribe_artist_window(
    store: &Store,
    sort: &[BridgeArtistSortCriterion],
    initial: ListWindow,
) -> coven::ReconfigurableLiveQuery<ListWindow, WindowRead<BridgeArtistSummary>, DbError> {
    let sort = artist_sort(sort);
    store
        .subscribe_reconfigurable(initial, move |window| artist_window_read(&sort, window))
        .process(artist_window_of)
}

/// Follow how many artists the list has. The count runs as a separate query
/// from the windows, because every artist added or removed changes it.
pub fn subscribe_artist_count(store: &Store) -> coven::LiveQuery<u64, DbError> {
    store.subscribe_row(ArtistListLengthParams {}).process(|row| to_u64(row.entries, "a count"))
}

/// Follow how many artists come before the row at a key; the caller changes
/// the key on the same query.
pub fn subscribe_artist_position(
    store: &Store,
    sort: &[BridgeArtistSortCriterion],
    initial: OrderKey,
) -> coven::ReconfigurableLiveQuery<OrderKey, u64, DbError> {
    let sort = artist_sort(sort);
    store
        .subscribe_reconfigurable(initial, move |key| artists_before_read(&sort, key))
        .process(|_, entries| to_u64(exactly_one::<coven::ReadAs<i64>, _>(entries)?, "a count"))
}

/// The key of the artist at `position`, or of the last one when the list ends
/// before it; `None` for an empty list.
pub async fn artist_key_at(
    store: &Store,
    sort: &[BridgeArtistSortCriterion],
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let sort = artist_sort(sort);
    store.read(move |sql| artist_key_at_on(&sql, &sort, position)).await
}

#[cfg(test)]
#[path = "artist_list_tests.rs"]
mod tests;
