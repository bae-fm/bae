//! A media browser's reads of tracks: a page of an album's tracks, their
//! count, and one track of a release.

use crate::types::BridgeListedTrack;
use bae_store::{statement_optional, DbError, ListPage, Store};

// The track `track` of the release `release`, as a list shows a track.
coven::read!(
    ReleaseTrack(release: String, track: String),
    r#"
    SELECT listed.*
    FROM @bae_records::records::spread_fragments::TrackRow AS track
    JOIN @bae_bridge_shared::reads::work_rows::ListedTrackRow AS listed
      ON listed.listed_track_id = track.track_id
    WHERE track.track_id = :track AND track.release_id = :release
"#
);

// A page of the album `album`'s tracks: those of its primary release at the
// places from `offset` on, in playing order, at most `limit`. A release holds
// one track at each position, so the position tells every two tracks apart.
coven::read!(
    AlbumTrackPage(album: String, offset: i64, limit: i64),
    r#"
    SELECT listed.*
    FROM @bae_records::records::fragments::PrimaryReleaseOfAlbum AS chosen
    CROSS JOIN @bae_records::records::spread_fragments::TrackRow AS track
            ON track.release_id = chosen.primary_release_id
    CROSS JOIN @bae_bridge_shared::reads::work_rows::ListedTrackRow AS listed
            ON listed.listed_track_id = track.track_id
    WHERE chosen.primary_of_album_id = :album
    ORDER BY track.position
    LIMIT :limit OFFSET :offset
"#
);

// How many tracks the album `album` lists: its primary release's.
coven::read!(
    AlbumTrackCount(album: String) { tracks: u64 },
    r#"
    SELECT COUNT(*) AS tracks
    FROM @bae_records::records::fragments::PrimaryReleaseOfAlbum AS chosen
    CROSS JOIN @bae_records::records::spread_fragments::TrackRow AS track
            ON track.release_id = chosen.primary_release_id
    WHERE chosen.primary_of_album_id = :album
"#
);

/// Follow one page of the album `album_id`'s tracks: the tracks at the page's
/// places as each write leaves them, as a media browser lists them.
pub fn subscribe_album_track_page(
    store: &Store,
    album_id: &str,
    page: ListPage,
) -> coven::LiveQuery<Vec<BridgeListedTrack>, DbError> {
    let statement = AlbumTrackPageParams {
        album: album_id.to_string(),
        offset: bae_store::list_windows::sql_bound(page.offset),
        limit: bae_store::list_windows::sql_bound(page.limit),
    };
    store.subscribe(statement).process(|rows| {
        rows.into_iter().map(|row| Ok(row.listed.record()?)).collect::<Result<_, DbError>>()
    })
}

/// Follow how many tracks the album `album_id` lists. The count runs as a
/// separate query from the pages' rows.
pub fn subscribe_album_track_count(
    store: &Store,
    album_id: &str,
) -> coven::LiveQuery<u64, DbError> {
    let statement = AlbumTrackCountParams { album: album_id.to_string() };
    store.subscribe_row(statement).process(|row| Ok(row.tracks))
}

/// The track `track_id` of the release `release_id` as a media browser's item
/// shows it, read once; `None` when the release has no such track.
pub async fn find_release_track(
    store: &Store,
    release_id: &str,
    track_id: &str,
) -> Result<Option<BridgeListedTrack>, DbError> {
    let statement =
        ReleaseTrackParams { release: release_id.to_string(), track: track_id.to_string() };
    store
        .read(move |sql| {
            statement_optional(&sql, &statement)?.map(|row| Ok(row.listed.record()?)).transpose()
        })
        .await
}

#[cfg(test)]
#[path = "browse_tracks_tests.rs"]
mod tests;
