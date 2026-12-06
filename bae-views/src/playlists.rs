//! The playlists the screens read live, one live query for each thing a
//! screen shows: the sidebar's list of playlists, the Add to playlist menu's
//! targets, whether the person can make a playlist, and a playlist page's head
//! and its entries (§5.3).

use super::*;
use crate::track_lists::track_ids;
pub use bae_members::collections::{PlaylistCover, PlaylistEntryRow, PlaylistSummary};
use bae_members::profiles::playlist_fragments::ListedPlaylist;

/// A playlist's page head: the playlist as its page names it.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaylistHead {
    pub summary: PlaylistSummary,
    /// Whether the playlist holds no entries, so its start is the one place
    /// its page takes dropped tracks.
    pub empty: bool,
}

/// A list of playlists in order, beside how many it has.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaylistList {
    pub playlists: Vec<PlaylistSummary>,
    /// How many playlists the list has.
    pub count: u64,
}

impl PlaylistList {
    /// The list of the playlists the rows hold, `count` as the query counted
    /// them. A row of a list with no playlists holds no playlist.
    fn of(count: u64, rows: Vec<Option<ListedPlaylist>>) -> Result<Self, DbError> {
        let playlists = rows
            .into_iter()
            .flatten()
            .map(ListedPlaylist::into_summary)
            .collect::<Result<_, _>>()?;
        Ok(Self { playlists, count })
    }
}

/// The entries of a playlist's page in order, one row each.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaylistEntries {
    pub rows: Vec<PlaylistEntryRow>,
}

// The playlist `playlist` as its page head shows it; no row when the library
// holds no such playlist, or `playlist` names none.
coven::read!(
    writer PlaylistPageHead(playlist: Option<String>),
    r#"
    SELECT playlist.*
    FROM @bae_members::profiles::playlist_fragments::ListedPlaylist AS playlist
    WHERE playlist.playlist_id = :playlist
"#
);

// The entries of the playlist `playlist`, one row each in its order, beside the
// library's rating systems. The read reads no playlist row: a playlist the
// library lacks has no entries.
coven::read!(
    writer PlaylistPageEntries(playlist: Option<String>),
    r#"
    SELECT paged.*, systems.*
    FROM @bae_members::profiles::playlist_fragments::PagedEntries(playlist: :playlist) AS paged
    JOIN @bae_members::profiles::rating_systems::LibraryRatingSystems AS systems ON 1
    ORDER BY paged.number
"#
);

// The playlists this device holds, by name in the device's language, then id:
// the sidebar's list. The read reads `name_sort`, so coven reruns it when the
// device's language changes.
coven::read!(
    writer SidebarPlaylists,
    r#"
    SELECT counted.*, playlist.*
    FROM @bae_members::profiles::playlist_fragments::PlaylistCount AS counted
    LEFT JOIN @bae_members::profiles::playlist_fragments::ListedPlaylist AS playlist ON 1
    JOIN @bae_records::records::name_sort::NameSortLanguage AS sort ON 1
    ORDER BY bae_name_key(playlist.playlist_name, sort.language), playlist.playlist_id
"#
);

// The person's own playlists, by name in the device's language, then id: where
// Add to playlist can put a track.
coven::read!(
    writer PlaylistAddTargets,
    r#"
    SELECT counted.*, playlist.*
    FROM @bae_members::profiles::playlist_fragments::OwnPlaylistCount AS counted
    LEFT JOIN @bae_members::profiles::playlist_fragments::ListedPlaylist AS playlist
           ON playlist.yours
    JOIN @bae_records::records::name_sort::NameSortLanguage AS sort ON 1
    ORDER BY bae_name_key(playlist.playlist_name, sort.language), playlist.playlist_id
"#
);

// Whether the person can make a playlist.
coven::read!(
    writer CanCreatePlaylist,
    r#"
    SELECT viewer.*
    FROM @bae_members::profiles::playlist_fragments::OwnProfileExists AS viewer
"#
);

// The rows of the playlist `playlist`'s entries numbered from 1 in its order:
// the tracks its page lists, a track once for each entry it is in.
coven::fragment!(
    PlaylistOrdered(playlist: Option<String>) { track_id: String, place: i64 },
    r#"
    SELECT entry.track_id, ROW_NUMBER() OVER (ORDER BY entry.position) AS place
    FROM @bae_members::profiles::playlist_fragments::PlaylistEntryTracks(playlist: :playlist) AS entry
"#
);

// The tracks of the playlist `playlist` from `anchor` to `target` in the order its page lists them.
coven::read!(
    writer PlaylistTrackRange(playlist: Option<String>, anchor: String, target: String),
    r#"
    SELECT shown.track_id
    FROM @bae_records::records::track_list::TrackRangeIn(
        anchor: :anchor, target: :target, ordered: (SELECT listed.track_id, listed.place FROM @crate::playlists::PlaylistOrdered(playlist: :playlist) AS listed)) AS shown
    ORDER BY shown.place
"#
);

// The tracks of the JSON array `picked` that the playlist `playlist` lists, in its order.
coven::read!(
    writer PlaylistPickedTracks(playlist: Option<String>, picked: String) { track_id: String },
    r#"
    SELECT shown.track_id
    FROM @bae_records::records::track_list::PickedTracksIn(
        picked: :picked, ordered: (SELECT listed.track_id, listed.place FROM @crate::playlists::PlaylistOrdered(playlist: :playlist) AS listed)) AS shown
    ORDER BY shown.place
"#
);

/// The count every row of a list's rows holds, which the list's query joins
/// to each row, or to the one row a list with no playlists has.
fn exactly_first<Row>(rows: &[Row], count: impl Fn(&Row) -> u64) -> Result<u64, DbError> {
    rows.first()
        .map(count)
        .ok_or_else(|| DbError::unreadable("a playlist list's count", None::<String>))
}

impl LibraryViews {
    /// The tracks of the playlist `playlist` from `anchor` to `target` in the
    /// order its page lists them, each track once at its first entry.
    pub async fn playlist_track_range(
        &self,
        playlist: String,
        anchor: String,
        target: String,
    ) -> Result<Vec<String>, DbError> {
        let statement = PlaylistTrackRangeParams { playlist: Some(playlist), anchor, target };
        Ok(track_ids!(self.store.read_rows(statement).await?))
    }

    /// The tracks of `picked` that the playlist `playlist` lists, in its order.
    pub async fn playlist_picked_tracks(
        &self,
        playlist: String,
        picked: Vec<String>,
    ) -> Result<Vec<String>, DbError> {
        let picked = serde_json::json!(picked).to_string();
        let statement = PlaylistPickedTracksParams { playlist: Some(playlist), picked };
        Ok(track_ids!(self.store.read_rows(statement).await?))
    }

    /// Every playlist this device holds, live, for the sidebar.
    pub fn subscribe_playlists(&self) -> coven::LiveQuery<PlaylistList, bae_store::DbError> {
        self.store.subscribe(SidebarPlaylistsParams {}).process(|rows| {
            let count = exactly_first(&rows, |row| row.counted.total())?;
            PlaylistList::of(count, rows.into_iter().map(|row| row.playlist).collect())
        })
    }

    /// The person's own playlists, live: the Add to playlist menu's targets.
    pub fn subscribe_playlist_add_targets(
        &self,
    ) -> coven::LiveQuery<PlaylistList, bae_store::DbError> {
        self.store.subscribe(PlaylistAddTargetsParams {}).process(|rows| {
            let count = exactly_first(&rows, |row| row.counted.total())?;
            PlaylistList::of(count, rows.into_iter().map(|row| row.playlist).collect())
        })
    }

    /// Whether the person can make a playlist, live.
    pub fn subscribe_can_create_playlist(&self) -> coven::LiveQuery<bool, bae_store::DbError> {
        self.store
            .subscribe_row(CanCreatePlaylistParams {})
            .process(|row| Ok(row.viewer.has_profile()))
    }

    /// Follow the head of the playlist `initial` names, or none; the page
    /// moves to another playlist through the request handle. `None` once the
    /// playlist is gone.
    pub fn subscribe_playlist_head(
        &self,
        initial: Option<String>,
    ) -> coven::ReconfigurableLiveQuery<Option<String>, Option<PlaylistHead>, bae_store::DbError>
    {
        self.store
            .subscribe_reconfigurable(initial, |id| {
                Ok(PlaylistPageHeadParams { playlist: id.clone() })
            })
            .process(|_, rows| {
                at_most_one::<PlaylistPageHeadParams, _>(rows)?
                    .map(|row| {
                        let summary = row.playlist.into_summary()?;
                        let empty = summary.track_count.count == 0;
                        Ok(PlaylistHead { summary, empty })
                    })
                    .transpose()
            })
    }

    /// Follow the entries of the playlist `initial` names, or none, in order;
    /// the page moves to another playlist through the request handle.
    pub fn subscribe_playlist_entries(
        &self,
        initial: Option<String>,
    ) -> coven::ReconfigurableLiveQuery<Option<String>, Option<PlaylistEntries>, bae_store::DbError>
    {
        self.store
            .subscribe_reconfigurable(initial, |id| {
                Ok(PlaylistPageEntriesParams { playlist: id.clone() })
            })
            .process(|id, rows| {
                id.as_ref()
                    .map(|_| {
                        let rows = rows
                            .into_iter()
                            .map(|row| row.paged.into_row(row.systems.track_system()?))
                            .collect::<Result<_, DbError>>()?;
                        Ok(PlaylistEntries { rows })
                    })
                    .transpose()
            })
    }
}

#[cfg(test)]
#[path = "playlists_tests.rs"]
mod tests;
