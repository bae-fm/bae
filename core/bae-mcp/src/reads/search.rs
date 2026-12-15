//! What `library_search` answers: the albums and the tracks a search finds,
//! each kind's first rows in the order the library's search lists them.

use bae_store::{DbError, Store};
use bae_util::search_text::search_pattern;
use bae_views::LibrarySearchQuery;

// The first `limit` albums the search pattern `pattern` finds, in title
// order, ties going by id, each with its place in that order, from 1, and
// what a list shows of the album.
coven::fragment!(
    FoundAlbumHits(pattern: Option<String>, limit: i64) { place: sql },
    r#"
    SELECT ROW_NUMBER() OVER (
               ORDER BY picked.searched_title_key, picked.searched_album_id) AS place,
           summary.*
    FROM @bae_views::album::search_albums::SearchedAlbums(
             pattern: :pattern, cap: :limit) AS picked
    CROSS JOIN @bae_records::records::fragments::AlbumSummary AS summary
            ON summary.summary_album_id = picked.searched_album_id
"#
);

// The first `limit` tracks the search pattern `pattern` finds, in title order,
// ties going by id, each with its place in that order, from 1, and the track
// as a list shows it.
coven::fragment!(
    FoundTrackHits(pattern: Option<String>, limit: i64) { place: sql },
    r#"
    SELECT ROW_NUMBER() OVER (ORDER BY picked.title_sort_key, picked.track_id) AS place,
           found_track.*
    FROM (SELECT found.track_id, found.title_sort_key
          FROM @bae_views::library_search::TracksFoundByTitle(pattern: :pattern) AS found
          ORDER BY found.title_sort_key, found.track_id
          LIMIT :limit) AS picked
    CROSS JOIN @bae_records::records::track_display::ListedTracks(
        given: @bae_members::profiles::fragments::OwnTrackRatings) AS found_track
            ON found_track.listed_track_id = picked.track_id
"#
);

// What the search pattern `pattern` finds: each kind's first `limit` rows. The
// row of the place `slot` holds each kind's hit at that place, none for a
// kind that lists fewer; `places` is the JSON array of the places, from 1 to
// `limit`.
coven::read!(
    FoundInLibrary(pattern: Option<String>, places: String, limit: i64),
    r#"
    SELECT album.*, track.*
    FROM json_each(:places) AS slot
    LEFT JOIN @crate::reads::search::FoundAlbumHits(pattern: :pattern, limit: :limit) AS album
           ON album.place = slot.value
    LEFT JOIN @crate::reads::search::FoundTrackHits(pattern: :pattern, limit: :limit) AS track
           ON track.place = slot.value
    ORDER BY slot.key
"#
);

/// The albums and tracks a search finds.
#[derive(Default)]
pub(crate) struct Found {
    pub(crate) albums: Vec<bae_records::DbAlbumSummary>,
    pub(crate) tracks: Vec<bae_members::profiles::ListedTrack>,
}

/// What the search `query` finds, at most `SEARCH_RESULT_LIMIT` of each kind.
pub(crate) async fn found(store: &Store, query: &LibrarySearchQuery) -> Result<Found, DbError> {
    let limit = bae_views::SEARCH_RESULT_LIMIT;
    let places: Vec<usize> = (1..=limit).collect();
    let statement = FoundInLibraryParams {
        pattern: Some(search_pattern(query.as_str())),
        places: serde_json::to_string(&places).expect("numbers serialize as JSON"),
        limit: bae_store::list_windows::sql_bound(limit as u64),
    };
    let mut found = Found::default();
    for row in store.read_rows(statement).await? {
        if let Some(hit) = row.album {
            found.albums.push(hit.summary.into_row()?.process()?);
        }
        if let Some(hit) = row.track {
            found.tracks.push(bae_members::profiles::ListedTrack::of_row(hit.found_track));
        }
    }
    Ok(found)
}
