//! The apps' playlist lists and page, and the order of tracks picked on the page.

use crate::types::{BridgeMemberRef, BridgeSharing};
use bae_bridge_shared::{BridgeCountLabel, BridgeDurationUnits, BridgeImageRef};
use bae_members::profiles::Sharing;
use bae_store::{DbError, Store};

/// The picture of a playlist.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePlaylistCover {
    /// The first entry's cover, if it has one.
    Single { cover: Option<BridgeImageRef> },
    /// Four releases' covers in the order their tracks first appear.
    Grid { covers: Vec<Option<BridgeImageRef>> },
}

// The language that orders playlist names.
coven::fragment!(
    PlaylistNameOrder { language: sql },
    r#"
    SELECT sort.language
    FROM @bae_records::records::name_sort::NameSortLanguage AS sort
"#
);

// The facts a playlist's list row can show. The add-target read uses `yours`
// to pick the device's own playlists.
coven::fragment!(
    PlaylistListItem {
        audience: coven::Audience,
        yours: bool,
        track_count: u64,
        covers: json<Vec<bae_members::profiles::playlist_fragments::PlaylistCoverDocument>>,
    },
    r#"
    SELECT playlist.playlist_id, playlist.playlist_name, playlist.audience,
           playlist.yours, playlist.track_count, playlist.covers
    FROM @bae_members::profiles::playlist_fragments::PlaylistFacts AS playlist
"#
);

// The playlists visible on the device, by name in the device's language and id.
coven::read!(
    SidebarPlaylists
    record Vec<BridgePlaylistListRow> {
        id: String = crate::reads::playlists::playlist_id(playlist.playlist_id)?,
        name = playlist.playlist_name,
        sharing: crate::types::BridgeSharing = crate::reads::playlists::sharing(playlist.audience),
        yours = playlist.yours,
        track_count: bae_bridge_shared::BridgeCountLabel =
            crate::reads::playlists::track_count(playlist.track_count),
        cover: crate::reads::playlists::BridgePlaylistCover =
            crate::reads::playlists::cover(playlist.covers),
    },
    r#"
    SELECT playlist.*
    FROM @crate::reads::playlists::PlaylistListItem AS playlist
    JOIN @crate::reads::playlists::PlaylistNameOrder AS sort ON 1
    ORDER BY bae_name_key(playlist.playlist_name, sort.language), playlist.playlist_id
"#
);

// The person's own playlists, by name in the device's language and id.
coven::read!(
    PlaylistAddTargets {
        audience: coven::Audience,
        track_count: u64,
        covers: json<Vec<bae_members::profiles::playlist_fragments::PlaylistCoverDocument>>,
    }
    record Vec<BridgePlaylistAddTarget> {
        id: String = crate::reads::playlists::playlist_id(playlist_id)?,
        name = playlist_name,
        sharing: crate::types::BridgeSharing = crate::reads::playlists::sharing(audience),
        track_count: bae_bridge_shared::BridgeCountLabel =
            crate::reads::playlists::track_count(track_count),
        cover: crate::reads::playlists::BridgePlaylistCover = crate::reads::playlists::cover(covers),
    },
    r#"
    SELECT playlist.playlist_id, playlist.playlist_name, playlist.audience,
           playlist.track_count, playlist.covers
    FROM @crate::reads::playlists::PlaylistListItem AS playlist
    JOIN @crate::reads::playlists::PlaylistNameOrder AS sort ON 1
    WHERE playlist.yours
    ORDER BY bae_name_key(playlist.playlist_name, sort.language), playlist.playlist_id
"#
);

// A playlist as its page shows it, with its owner's name and avatar.
coven::fragment!(
    PlaylistPageSummary {
        audience: coven::Audience,
        yours: bool,
        track_count: u64,
        total_duration_ms: u64,
        covers: json<Vec<bae_members::profiles::playlist_fragments::PlaylistCoverDocument>>,
        profile_id: coven::MemberId,
        avatar_version: Option<String>,
    }
    record BridgePlaylistSummary {
        id: String = crate::reads::playlists::playlist_id(playlist_id)?,
        name = playlist_name,
        sharing: crate::types::BridgeSharing = crate::reads::playlists::sharing(audience),
        owner: crate::types::BridgeMemberRef =
            crate::reads::playlists::owner(profile_id, owner_name, avatar_version),
        yours,
        header_sharing: Option<crate::types::BridgeSharing> =
            crate::reads::playlists::header_sharing(yours, audience),
        track_count: bae_bridge_shared::BridgeCountLabel =
            crate::reads::playlists::track_count(track_count),
        total_duration: Option<bae_bridge_shared::BridgeDurationUnits> =
            crate::reads::playlists::duration(total_duration_ms),
        cover: crate::reads::playlists::BridgePlaylistCover = crate::reads::playlists::cover(covers),
    },
    r#"
    SELECT playlist.playlist_id, playlist.playlist_name, playlist.audience, playlist.yours,
           playlist.track_count, playlist.total_duration_ms, playlist.covers,
           profile.id AS profile_id, profile.name AS owner_name, profile.version AS avatar_version
    FROM @bae_members::profiles::playlist_fragments::PlaylistFacts AS playlist
    JOIN @bae_members::profiles::fragments::ProfileRow AS profile ON profile.id = playlist.profile_id
"#
);

// No head for a playlist the library lacks.
coven::read!(
    PlaylistPageHead(playlist: String) { empty: bool }
    record Option<BridgePlaylistHead> { summary, empty },
    r#"
    SELECT summary.*, summary.track_count = 0 AS empty
    FROM @crate::reads::playlists::PlaylistPageSummary AS summary
    WHERE summary.playlist_id = :playlist
"#
);

// An entry's own place and available moves.
coven::fragment!(
    PlaylistPageEntry(playlist: String) {
        position_id: String,
        track_id: sql,
        number: u64,
        can_move_up: bool,
        can_move_down: bool,
    },
    r#"
    SELECT entry.position_id, entry.track_id, entry.number, entry.can_move_up, entry.can_move_down
    FROM @bae_members::profiles::playlist_fragments::OrderedPlaylistEntries(playlist: :playlist) AS entry
"#
);

// The entries in playlist order. The playlist itself has a separate query.
coven::read!(
    PlaylistPageEntries(playlist: String)
    record Vec<BridgePlaylistEntryRow> {
        position_id: String = crate::reads::playlists::position_id(entry.position_id)?,
        track,
        number = entry.number,
        can_move_up = entry.can_move_up,
        can_move_down = entry.can_move_down,
    },
    r#"
    SELECT entry.*, track.*
    FROM @crate::reads::playlists::PlaylistPageEntry(playlist: :playlist) AS entry
    JOIN @bae_bridge_shared::reads::work_rows::ListedTrackRow AS track ON track.listed_track_id = entry.track_id
    ORDER BY entry.number
"#
);

coven::fragment!(
    PlaylistCreator { has_profile: bool },
    r#"
    SELECT viewer.has_profile
    FROM @bae_members::profiles::playlist_fragments::OwnProfileExists AS viewer
"#
);

coven::read!(
    CanCreatePlaylist record Option<BridgeCanCreatePlaylist> { can_create = viewer.has_profile },
    r#"
    SELECT viewer.* FROM @crate::reads::playlists::PlaylistCreator AS viewer
"#
);

pub(crate) fn playlist_id(id: String) -> Result<String, DbError> {
    uuid::Uuid::parse_str(&id)
        .map(|id| id.to_string())
        .map_err(|_| DbError::unreadable("a playlist's id", id))
}

pub(crate) fn position_id(id: String) -> Result<String, DbError> {
    uuid::Uuid::parse_str(&id)
        .map(|id| id.to_string())
        .map_err(|_| DbError::unreadable("a playlist entry's id", id))
}

pub(crate) fn sharing(audience: coven::Audience) -> BridgeSharing {
    BridgeSharing::from_core(Sharing::of_audience(audience))
}

pub(crate) fn header_sharing(yours: bool, audience: coven::Audience) -> Option<BridgeSharing> {
    yours.then(|| sharing(audience))
}

pub(crate) fn owner(
    id: coven::MemberId,
    name: String,
    avatar_version: Option<String>,
) -> BridgeMemberRef {
    BridgeMemberRef {
        member: id.0.to_string(),
        initials: bae_members::profiles::initials(&name),
        name,
        avatar_version,
    }
}

pub(crate) fn duration(ms: u64) -> Option<BridgeDurationUnits> {
    bae_util::duration::DurationUnits::from_millis(ms).map(BridgeDurationUnits::from_core)
}

pub(crate) fn track_count(count: u64) -> BridgeCountLabel {
    BridgeCountLabel { key: "core.library.track_count".to_string(), count }
}

pub(crate) fn cover(
    documents: Vec<bae_members::profiles::playlist_fragments::PlaylistCoverDocument>,
) -> BridgePlaylistCover {
    let mut covers = documents.into_iter().map(|cover| {
        let (release, version) = cover.into_parts();
        bae_records::cover_ref(&release, version)
    });
    if covers.len() == 4 {
        BridgePlaylistCover::Grid { covers: covers.collect() }
    } else {
        BridgePlaylistCover::Single { cover: covers.next().flatten() }
    }
}

pub(crate) fn subscribe_playlists(
    store: &Store,
) -> coven::LiveQuery<Vec<BridgePlaylistListRow>, DbError> {
    store
        .subscribe(SidebarPlaylistsParams {})
        .process(|rows| Ok(SidebarPlaylistsRow::records(rows)?))
}

pub(crate) fn subscribe_playlist_add_targets(
    store: &Store,
) -> coven::LiveQuery<Vec<BridgePlaylistAddTarget>, DbError> {
    store
        .subscribe(PlaylistAddTargetsParams {})
        .process(|rows| Ok(PlaylistAddTargetsRow::records(rows)?))
}

pub(crate) fn subscribe_can_create_playlist(
    store: &Store,
) -> coven::LiveQuery<BridgeCanCreatePlaylist, DbError> {
    store.subscribe(CanCreatePlaylistParams {}).process(|rows| {
        CanCreatePlaylistRow::records(rows)?
            .ok_or_else(|| DbError::unreadable("whether the device has a profile", None::<String>))
    })
}

pub(crate) fn subscribe_playlist_head(
    store: &Store,
    initial: Option<String>,
) -> coven::ReconfigurableLiveQuery<Option<String>, Option<BridgePlaylistHead>, DbError> {
    store
        .subscribe_reconfigurable(initial, |request| {
            Ok(coven::Maybe::new(request.clone(), |playlist| PlaylistPageHeadParams {
                playlist: playlist.clone(),
            }))
        })
        .process(|_, rows| {
            Ok(rows.map(|(_, rows)| PlaylistPageHeadRow::records(rows)).transpose()?.flatten())
        })
}

pub(crate) fn subscribe_playlist_entries(
    store: &Store,
    initial: Option<String>,
) -> coven::ReconfigurableLiveQuery<Option<String>, Option<Vec<BridgePlaylistEntryRow>>, DbError> {
    store
        .subscribe_reconfigurable(initial, |request| {
            Ok(coven::Maybe::new(request.clone(), |playlist| PlaylistPageEntriesParams {
                playlist: playlist.clone(),
            }))
        })
        .process(|_, rows| {
            Ok(rows.map(|(_, rows)| PlaylistPageEntriesRow::records(rows)).transpose()?)
        })
}

// The rows of the playlist `playlist`'s entries numbered from 1 in its order:
// the tracks its page lists, a track once for each entry it is in.
coven::fragment!(
    PlaylistOrdered(playlist: String) { track_id: sql, place: sql },
    r#"
    SELECT entry.track_id, ROW_NUMBER() OVER (ORDER BY entry.position) AS place
    FROM @bae_members::profiles::playlist_fragments::PlaylistEntryTracks(playlist: :playlist) AS entry
"#
);

// The tracks of the playlist `playlist` from `anchor` to `target` in the order its page lists them.
coven::read!(
    PlaylistTrackRange(playlist: String, anchor: String, target: String),
    r#"
    SELECT shown.track_id
    FROM @bae_records::records::track_list::TrackRangeIn(
        anchor: :anchor, target: :target, ordered: (SELECT listed.track_id, listed.place FROM @crate::reads::playlists::PlaylistOrdered(playlist: :playlist) AS listed)) AS shown
    ORDER BY shown.place
"#
);

// The tracks of the JSON array `picked` that the playlist `playlist` lists, in its order.
coven::read!(
    PlaylistPickedTracks(playlist: String, picked: String) { track_id: String },
    r#"
    SELECT shown.track_id
    FROM @bae_records::records::track_list::PickedTracksIn(
        picked: :picked, ordered: (SELECT listed.track_id, listed.place FROM @crate::reads::playlists::PlaylistOrdered(playlist: :playlist) AS listed)) AS shown
    ORDER BY shown.place
"#
);

/// The tracks between the two picks in playlist order, one of each.
pub(crate) async fn playlist_track_range(
    store: &Store,
    playlist: String,
    anchor: String,
    target: String,
) -> Result<Vec<String>, DbError> {
    let rows = store.read_rows(PlaylistTrackRangeParams { playlist, anchor, target }).await?;
    Ok(rows.into_iter().map(|row| row.track_id).collect())
}

/// The picked tracks in playlist order, one of each.
pub(crate) async fn playlist_picked_tracks(
    store: &Store,
    playlist: String,
    picked: Vec<String>,
) -> Result<Vec<String>, DbError> {
    let picked = serde_json::json!(picked).to_string();
    let rows = store.read_rows(PlaylistPickedTracksParams { playlist, picked }).await?;
    Ok(rows.into_iter().map(|row| row.track_id).collect())
}

#[cfg(test)]
#[path = "playlists_tests.rs"]
mod tests;
