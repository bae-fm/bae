//! The album views: an album's detail, an album's tracks as a list, and the
//! albums a search lists (`search_albums`).

use super::*;
pub(crate) use card::{
    appearance_of, AlbumCardRow, PersonAlbumCountParams, PersonAlbumKeyAtParams,
    PersonAlbumTopParams, PersonAlbumWindowParams, PersonAlbumsBeforeParams,
};
pub(crate) mod card;
pub mod detail;
pub use detail::{resolve_album_track_list, AlbumTrackListRows};
pub(crate) mod search_albums;

impl LibraryViews {
    /// Follow one page of the album `album_id`'s tracks: the tracks at the
    /// page's places as each write leaves them, as a media browser lists
    /// them.
    pub fn subscribe_album_track_page(
        &self,
        album_id: &str,
        page: ListPage,
    ) -> coven::LiveQuery<Vec<bae_members::profiles::ListedTrack>, bae_store::DbError> {
        let statement = AlbumTrackPageParams {
            album: album_id.to_string(),
            offset: bae_store::list_windows::sql_bound(page.offset),
            limit: bae_store::list_windows::sql_bound(page.limit),
        };
        self.store.subscribe(statement).process(|rows| {
            Ok(rows
                .into_iter()
                .map(|row| bae_members::profiles::ListedTrack::of_row(row.shown_track))
                .collect())
        })
    }

    /// Follow how many tracks the album `album_id` lists. The count runs as a
    /// separate query from the pages' rows.
    pub fn subscribe_album_track_count(
        &self,
        album_id: &str,
    ) -> coven::LiveQuery<u64, bae_store::DbError> {
        let statement = AlbumTrackCountParams { album: album_id.to_string() };
        self.store.subscribe_row(statement).process(|row| Ok(row.tracks))
    }

    /// The track `track_id` of the release `release_id` as a browse item shows
    /// it, read once; `None` when the release has no such track.
    pub async fn find_release_track(
        &self,
        release_id: &str,
        track_id: &str,
    ) -> Result<Option<bae_members::profiles::ListedTrack>, DbError> {
        let statement =
            ReleaseTrackParams { release: release_id.to_string(), track: track_id.to_string() };
        self.store
            .read(move |sql| statement_optional(&sql, &statement))
            .process(|row| {
                Ok(row.map(|row| bae_members::profiles::ListedTrack::of_row(row.shown_track)))
            })
            .await
    }
}

// The track `track` of the release `release`, as playback shows a track.
coven::read!(
    ReleaseTrack(release: String, track: String),
    r#"
    SELECT shown_track.*
    FROM @bae_records::records::spread_fragments::TrackRow AS track
    JOIN @bae_records::records::track_display::ListedTracks(
        given: @bae_members::profiles::fragments::OwnTrackRatings) AS shown_track
      ON shown_track.listed_track_id = track.track_id
    WHERE track.track_id = :track AND track.release_id = :release
"#
);

// A page of the album `album`'s tracks: those of its primary release at the
// places from `offset` on, in playing order, at most `limit`. A release holds
// one track at each position, so the position tells every two tracks apart.
coven::read!(
    AlbumTrackPage(album: String, offset: i64, limit: i64),
    r#"
    SELECT shown_track.*
    FROM @bae_records::records::fragments::PrimaryReleaseOfAlbum AS chosen
    CROSS JOIN @bae_records::records::spread_fragments::TrackRow AS track
            ON track.release_id = chosen.primary_release_id
    CROSS JOIN @bae_records::records::track_display::ListedTracks(
        given: @bae_members::profiles::fragments::OwnTrackRatings) AS shown_track
            ON shown_track.listed_track_id = track.track_id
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

#[cfg(test)]
mod item_tests;

#[cfg(test)]
#[path = "album/tracks_tests.rs"]
mod track_list_tests;

#[cfg(test)]
#[path = "album_tests.rs"]
mod tests;

#[cfg(test)]
mod detail_tests;
