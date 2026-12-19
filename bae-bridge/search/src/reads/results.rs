//! What a library search finds: the albums, tracks, artists, composers and
//! works a query finds, read as one statement, and the track a spoken "play"
//! of the query plays.

use bae_store::list_windows::sql_bound;
use bae_store::query::to_u64;
use bae_store::{DbError, Store};
use bae_util::search_text::search_pattern;
use bae_views::LibrarySearchQuery;

use crate::{BridgeSearchResults, BridgeSearchSectionCounts};

// The first `limit` tracks that hold the search pattern `pattern`, in title
// order, ties going by id, each with its place in that order, from 1, how many
// tracks these are, and the track as a list that marks the current track shows
// it.
coven::fragment!(
    FoundTracks(pattern: Option<String>, limit: i64) { place: sql, listed: i64 },
    r#"
    SELECT ROW_NUMBER() OVER (ORDER BY picked.title_sort_key, picked.track_id) AS place,
           COUNT(*) OVER () AS listed, shown.*
    FROM (SELECT found.track_id, found.title_sort_key
          FROM @bae_views::library_search::TracksFoundByTitle(pattern: :pattern) AS found
          ORDER BY found.title_sort_key, found.track_id
          LIMIT :limit) AS picked
    CROSS JOIN @bae_bridge_shared::reads::work_rows::TrackListRow AS shown
            ON shown.listed_track_id = picked.track_id
"#
);

// The first `limit` artists library search finds for `pattern`, in name
// order, ties going by id, each with its place in that order, from 1, how many
// artists these are, and the artist as the artist list shows it.
coven::fragment!(
    FoundArtists(pattern: Option<String>, limit: i64) { place: sql, listed: i64 },
    r#"
    SELECT ROW_NUMBER() OVER (ORDER BY picked.name_sort_key, picked.person_id) AS place,
           COUNT(*) OVER () AS listed, shown.*
    FROM (SELECT listing.person_id, listing.name_sort_key
          FROM @bae_views::fragments::ArtistListing AS listing
          WHERE listing.person_id IN (
              SELECT matched.person_id
              FROM @bae_views::album_search::ArtistsFound(pattern: :pattern) AS matched)
          ORDER BY listing.name_sort_key, listing.person_id
          LIMIT :limit) AS picked
    CROSS JOIN @bae_bridge_shared::reads::person_rows::ArtistRow AS shown
            ON shown.listed_id = picked.person_id
"#
);

// The first `limit` composers library search finds for `pattern`, in name
// order, ties going by id, each with its place in that order, from 1, how many
// composers these are, and the composer as the composer list shows it.
coven::fragment!(
    FoundComposers(pattern: Option<String>, limit: i64) { place: sql, listed: i64 },
    r#"
    SELECT ROW_NUMBER() OVER (ORDER BY picked.name_sort_key, picked.person_id) AS place,
           COUNT(*) OVER () AS listed, shown.*
    FROM (SELECT listing.person_id, listing.name_sort_key
          FROM @bae_views::fragments::ComposerListing AS listing
          WHERE listing.person_id IN (
              SELECT matched.person_id
              FROM @bae_views::album_search::ArtistsFound(pattern: :pattern) AS matched)
          ORDER BY listing.name_sort_key, listing.person_id
          LIMIT :limit) AS picked
    CROSS JOIN @bae_bridge_shared::reads::person_rows::ComposerRow AS shown
            ON shown.listed_id = picked.person_id
"#
);

// The first `limit` works whose title holds the search pattern `pattern`, in
// title order, ties going by id, each with its place in that order, from 1, how
// many works these are, and the work as its rows show it.
coven::fragment!(
    FoundWorks(pattern: Option<String>, limit: i64) { place: sql, listed: i64 },
    r#"
    SELECT ROW_NUMBER() OVER (ORDER BY picked.title_sort_key, picked.work_id) AS place,
           COUNT(*) OVER () AS listed, shown.*
    FROM (SELECT found.work_id, found.title_sort_key
          FROM @bae_views::library_search::WorksFoundByTitle(pattern: :pattern) AS found
          ORDER BY found.title_sort_key, found.work_id
          LIMIT :limit) AS picked
    CROSS JOIN @bae_bridge_shared::reads::work_rows::ListedWork AS shown
            ON shown.work_id = picked.work_id
"#
);

// What the search pattern `pattern` finds: each kind's first `limit` rows in
// its order. The row of the place `slot` holds each kind's hit at that place,
// none for a kind that lists fewer; `places` is the JSON array of the places,
// from 1 to `limit`, and 1 for a `limit` of 0. `found`: whether any kind has a
// match, through the conditions that list each kind.
coven::read!(
    LibrarySearch(pattern: Option<String>, places: String, limit: i64) { found: bool },
    r#"
    SELECT (EXISTS (SELECT 1
                    FROM @bae_records::records::fragments::AlbumRow AS held
                    WHERE held.row_album_id IN (
                        SELECT matched.album_id
                        FROM @bae_views::album_search::AlbumsFound(pattern: :pattern) AS matched))
            OR EXISTS (SELECT 1
                       FROM @bae_views::library_search::TracksTitled(pattern: :pattern) AS matched)
            OR EXISTS (SELECT 1 FROM @bae_views::fragments::ArtistListing AS listing
                       WHERE listing.person_id IN (
                           SELECT matched.person_id
                           FROM @bae_views::album_search::ArtistsFound(
                                    pattern: :pattern) AS matched))
            OR EXISTS (SELECT 1 FROM @bae_views::fragments::ComposerListing AS listing
                       WHERE listing.person_id IN (
                           SELECT matched.person_id
                           FROM @bae_views::album_search::ArtistsFound(
                                    pattern: :pattern) AS matched))
            OR EXISTS (SELECT 1
                       FROM @bae_views::library_search::WorksTitled(pattern: :pattern) AS matched))
               AS found,
           album.*, track.*, artist.*, composer.*, work.*
    FROM json_each(:places) AS slot
    LEFT JOIN @crate::reads::albums::FoundAlbums(pattern: :pattern, limit: :limit) AS album
           ON album.place = slot.value
    LEFT JOIN @crate::reads::results::FoundTracks(pattern: :pattern, limit: :limit) AS track
           ON track.place = slot.value
    LEFT JOIN @crate::reads::results::FoundArtists(pattern: :pattern, limit: :limit) AS artist
           ON artist.place = slot.value
    LEFT JOIN @crate::reads::results::FoundComposers(pattern: :pattern, limit: :limit) AS composer
           ON composer.place = slot.value
    LEFT JOIN @crate::reads::results::FoundWorks(pattern: :pattern, limit: :limit) AS work
           ON work.place = slot.value
    ORDER BY slot.key
"#
);

// The track a spoken "play" of the search pattern `pattern` plays: the first
// track it finds in title order, and failing that, the first track of the
// first album it finds, in title order, whose primary release has one.
coven::read!(
    TopPlayable(pattern: Option<String>) {
        release_id: String,
        track_id: String
    }
    record Option<BridgeTopPlayable> { release_id, track_id },
    r#"
    SELECT playable.release_id, playable.track_id
    FROM (
        SELECT 0 AS rank, track.release_id, track.track_id
        FROM (SELECT found.track_id
              FROM @bae_views::library_search::TracksFoundByTitle(pattern: :pattern) AS found
              ORDER BY found.title_sort_key, found.track_id
              LIMIT 1) AS picked
        CROSS JOIN @bae_records::records::browse_fragments::TrackRecord AS track
                ON track.track_id = picked.track_id
        UNION ALL
        SELECT 1 AS rank, album_track.release_id, album_track.track_id
        FROM (SELECT held.release_id, held.track_id
              FROM @bae_views::album::search_albums::AlbumsFoundByTitle(pattern: :pattern) AS found
              CROSS JOIN @bae_records::records::fragments::PrimaryReleaseOfAlbum AS chosen
                      ON chosen.primary_of_album_id = found.searched_album_id
              CROSS JOIN @bae_records::records::spread_fragments::TrackRow AS held
                      ON held.release_id = chosen.primary_release_id
              ORDER BY found.searched_title_key, found.searched_album_id, held.position
              LIMIT 1) AS album_track
    ) AS playable
    ORDER BY playable.rank
    LIMIT 1
"#
);

/// The read of what `query` finds, each kind listing at most `limit` rows.
fn library_search(query: &LibrarySearchQuery, limit: usize) -> LibrarySearchParams {
    // A row for each place a list can fill, and one at least, which says
    // whether the search found anything.
    let places: Vec<usize> = (1..=limit.max(1)).collect();
    LibrarySearchParams {
        pattern: Some(search_pattern(query.as_str())),
        places: serde_json::to_string(&places).expect("numbers serialize as JSON"),
        limit: sql_bound(limit as u64),
    }
}

/// The five lists [`LibrarySearch`]'s rows hold, each in its order, and how
/// many rows each lists, as its first row counts them.
fn search_results(rows: Vec<LibrarySearchRow>) -> Result<BridgeSearchResults, DbError> {
    let mut results = BridgeSearchResults::default();
    let BridgeSearchSectionCounts { albums, tracks, artists, composers, works } =
        &mut results.section_counts;
    let count = |listed: i64| to_u64(listed, "a list's count");
    for row in rows {
        results.found = row.found;
        if let Some(hit) = row.album {
            *albums = count(hit.listed)?;
            results.albums.push(hit.card.record()?);
        }
        if let Some(hit) = row.track {
            *tracks = count(hit.listed)?;
            results.tracks.push(hit.shown.record()?);
        }
        if let Some(hit) = row.artist {
            *artists = count(hit.listed)?;
            results.artists.push(hit.shown.record()?);
        }
        if let Some(hit) = row.composer {
            *composers = count(hit.listed)?;
            results.composers.push(hit.shown.record()?);
        }
        if let Some(hit) = row.work {
            *works = count(hit.listed)?;
            results.works.push(hit.shown.record()?);
        }
    }
    Ok(results)
}

/// Follow what a search finds, each kind listing at most `limit` rows. The
/// request is the parsed query; `None` is no search, which reads nothing and
/// delivers no results. A new query moves this subscription's request rather
/// than opening another.
pub(crate) fn subscribe_library_search(
    store: &Store,
    limit: usize,
) -> coven::ReconfigurableLiveQuery<Option<LibrarySearchQuery>, BridgeSearchResults, DbError> {
    store
        .subscribe_reconfigurable(None, move |request: &Option<LibrarySearchQuery>| {
            Ok(coven::Maybe::new(request.clone(), |query| library_search(query, limit)))
        })
        .process(|_, rows| {
            Ok(rows.map(|(_, rows)| search_results(rows)).transpose()?.unwrap_or_default())
        })
}

/// The track a spoken "play" of `query` plays: the first track the search
/// finds, else the first track of the first album it finds that has one. The
/// statement reads that track alone, not the whole search.
pub(crate) async fn top_playable(
    store: &Store,
    query: &LibrarySearchQuery,
) -> Result<Option<BridgeTopPlayable>, DbError> {
    let statement = TopPlayableParams { pattern: Some(search_pattern(query.as_str())) };
    let rows = store.read_rows(statement).await?;
    Ok(TopPlayableRow::records(rows)?)
}

#[cfg(test)]
#[path = "results_tests.rs"]
mod tests;
