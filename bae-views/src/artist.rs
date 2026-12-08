//! The artist views: the artist list.
//!
//! Its tables and the triggers keeping them are `artist.sql`.

use super::*;
use bae_records::records::files::PersonImageVersion;

mod list;
pub(crate) use list::{
    artist_key_at_on, artist_sort, artist_window_of, artist_window_read, artists_before_read,
    ArtistListLengthParams,
};
#[cfg(test)]
pub(crate) use list::{artist_window_on, artists_before_on};

impl LibraryViews {
    /// Follow one window of the artist list under `sort`: the rows from a key
    /// of its order on.
    pub fn subscribe_artist_window(
        &self,
        sort: &[ArtistSortCriterion],
        initial: ListWindow,
    ) -> coven::ReconfigurableLiveQuery<ListWindow, WindowRead<DbArtistSummary>, bae_store::DbError>
    {
        let sort = artist_sort(sort);
        self.store
            .subscribe_reconfigurable(initial, move |window| artist_window_read(&sort, window))
            .process(artist_window_of)
    }

    /// Follow how many artists the list has. The count runs as a separate
    /// query from the windows, because every artist added or removed changes
    /// it.
    pub fn subscribe_artist_count(&self) -> coven::LiveQuery<u64, bae_store::DbError> {
        self.store.subscribe_row(ArtistListLengthParams {}).process(|row| list_count(row.entries))
    }

    /// Follow how many artists come before the row at a key; the caller
    /// changes the key on the same query.
    pub fn subscribe_artist_position(
        &self,
        sort: &[ArtistSortCriterion],
        initial: OrderKey,
    ) -> coven::ReconfigurableLiveQuery<OrderKey, u64, bae_store::DbError> {
        let sort = artist_sort(sort);
        self.store
            .subscribe_reconfigurable(initial, move |key| artists_before_read(&sort, key))
            .process(|_, entries| list_count(exactly_one::<coven::ReadAs<i64>, _>(entries)?))
    }

    /// The key of the artist at `position`, or of the last one when the list
    /// ends before it; `None` for an empty list.
    pub async fn artist_key_at(
        &self,
        sort: &[ArtistSortCriterion],
        position: u64,
    ) -> Result<Option<OrderKey>, DbError> {
        let sort = artist_sort(sort);
        self.store.read(move |sql| artist_key_at_on(&sql, &sort, position)).await
    }
}

/// One delivery of an artist list window as the list shows it.
pub fn resolve_artist_window(read: WindowRead<DbArtistSummary>) -> crate::ListWindowValue {
    crate::ListWindowValue::of(read, crate::ListRows::Artists)
}

// Each artist the artist list shows (`artist_listing`), with its count of the
// albums whose credit lists (`album_people`) show it, and its image's
// version. A track's credits (`track_people`) list no artist. Various Artists
// is an `people` row like any other and lists like one.
coven::fragment!(
    ListedArtist { listed_id: sql },
    r#"
    SELECT listing.person_id AS listed_id, listing.album_count, artist.*, image.*
    FROM artist_listing AS listing
    JOIN @bae_records::records::browse_fragments::PersonRecord AS artist
      ON artist.person_id = listing.person_id
    LEFT JOIN @bae_records::records::files::PersonImageVersion AS image
           ON image.id = listing.person_id
"#
);

impl ListedArtist {
    /// The artist as its row shows it.
    pub(crate) fn into_summary(self) -> Result<DbArtistSummary, DbError> {
        Ok(DbArtistSummary::of(
            self.artist.into_person()?,
            self.image.and_then(PersonImageVersion::into_version),
            self.album_count,
        ))
    }
}

// The first `limit` artists library search finds for `pattern`, in name
// order, ties going by id, each with its place in that order, from 1, how many
// artists these are, and the artist as the artist list shows it.
coven::fragment!(
    FoundArtists(pattern: Option<String>, limit: i64) { place: sql, listed: i64 },
    r#"
    SELECT ROW_NUMBER() OVER (ORDER BY picked.name_sort_key, picked.person_id) AS place,
           COUNT(*) OVER () AS listed, shown.*
    FROM (SELECT listing.person_id, listing.name_sort_key
          FROM artist_listing AS listing
          WHERE listing.person_id IN (
              SELECT matched.person_id
              FROM @crate::album_search::ArtistsFound(pattern: :pattern) AS matched)
          ORDER BY listing.name_sort_key, listing.person_id
          LIMIT :limit) AS picked
    CROSS JOIN @crate::artist::ListedArtist AS shown ON shown.listed_id = picked.person_id
"#
);

#[cfg(test)]
#[path = "artist_tests.rs"]
mod tests;
