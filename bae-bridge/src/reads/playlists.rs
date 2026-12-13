//! The apps' playlist lists and page, and the order of tracks picked on the page.

use crate::types::{BridgeMemberRef, BridgePlaylistCover, BridgeSharing};
use bae_bridge_shared::{BridgeCountLabel, BridgeDurationUnits};
use bae_members::profiles::Sharing;
use bae_store::{exactly_one, DbError, Store};

// The facts each playlist card shows.
coven::fragment!(
    PlaylistCard {
        audience: coven::Audience,
        track_count: u64,
        covers: json<Vec<bae_members::profiles::playlist_fragments::PlaylistCoverDocument>>,
    }
    record BridgePlaylistCard {
        id: String = crate::reads::playlists::playlist_id(playlist_id)?,
        name = playlist_name,
        sharing: crate::types::BridgeSharing = crate::reads::playlists::sharing(audience),
        track_count: bae_bridge_shared::BridgeCountLabel =
            crate::reads::playlists::track_count(track_count),
        cover: crate::types::BridgePlaylistCover = crate::reads::playlists::cover(covers),
    },
    r#"
    SELECT playlist.playlist_id, playlist.playlist_name, playlist.audience,
           playlist.track_count, playlist.covers
    FROM @bae_members::profiles::playlist_fragments::PlaylistFacts AS playlist
"#
);

// The playlists a listing and its count use. Add to playlist lists only the
// person's own playlists, and the sidebar uses ownership to allow drops.
coven::fragment!(
    ListedPlaylistIds { playlist_id: sql, yours: sql },
    r#"
    SELECT listed.playlist_id, listed.yours
    FROM @bae_members::profiles::playlist_fragments::PlaylistOwnership AS listed
"#
);

coven::fragment!(
    OwnPlaylistIds { playlist_id: sql },
    r#"
    SELECT listed.playlist_id
    FROM @crate::reads::playlists::ListedPlaylistIds AS listed
    WHERE listed.yours
"#
);

// The playlists visible on the device, by name in the device's language and id.
coven::read!(
    SidebarPlaylists { can_add: bool }
    record Vec<BridgePlaylistListRow> { playlist, yours = can_add },
    r#"
    SELECT playlist.*, listed.yours AS can_add
    FROM @crate::reads::playlists::ListedPlaylistIds AS listed
    JOIN @crate::reads::playlists::PlaylistCard AS playlist ON playlist.playlist_id = listed.playlist_id
    JOIN @crate::reads::NameOrder AS sort ON 1
    ORDER BY bae_name_key(playlist.playlist_name, sort.language), playlist.playlist_id
"#
);

// The person's own playlists, by name in the device's language and id.
coven::read!(
    PlaylistAddTargets,
    r#"
    SELECT playlist.*
    FROM @crate::reads::playlists::OwnPlaylistIds AS listed
    JOIN @crate::reads::playlists::PlaylistCard AS playlist ON playlist.playlist_id = listed.playlist_id
    JOIN @crate::reads::NameOrder AS sort ON 1
    ORDER BY bae_name_key(playlist.playlist_name, sort.language), playlist.playlist_id
"#
);

// The number of playlists in a listing.
coven::read!(
    SidebarPlaylistCount { total: u64 },
    r#"
    SELECT count(*) AS total
    FROM @crate::reads::playlists::ListedPlaylistIds AS listed
"#
);

coven::read!(
    PlaylistAddTargetCount { total: u64 },
    r#"
    SELECT count(*) AS total
    FROM @crate::reads::playlists::OwnPlaylistIds AS listed
"#
);

// A playlist as its page shows it, with its owner's name and avatar.
coven::fragment!(
    PlaylistPageSummary {
        playlist_id: sql,
        is_empty: sql,
        audience: coven::Audience,
        yours: bool,
        total_duration_ms: u64,
        profile_id: coven::MemberId,
        avatar_version: Option<String>,
    }
    record BridgePlaylistSummary {
        card,
        owner: crate::types::BridgeMemberRef =
            crate::reads::playlists::owner(profile_id, owner_name, avatar_version),
        yours,
        header_sharing: Option<crate::types::BridgeSharing> =
            crate::reads::playlists::header_sharing(yours, audience),
        total_duration: Option<bae_bridge_shared::BridgeDurationUnits> =
            crate::reads::playlists::duration(total_duration_ms),
    },
    r#"
    SELECT card.*, playlist.playlist_id, card.track_count = 0 AS is_empty,
           playlist.audience, listed.yours, playlist.total_duration_ms,
           profile.id AS profile_id, profile.name AS owner_name, profile.version AS avatar_version
    FROM @bae_members::profiles::playlist_fragments::PlaylistFacts AS playlist
    JOIN @crate::reads::playlists::PlaylistCard AS card ON card.playlist_id = playlist.playlist_id
    JOIN @crate::reads::playlists::ListedPlaylistIds AS listed ON listed.playlist_id = playlist.playlist_id
    JOIN @bae_members::profiles::fragments::ProfileRow AS profile ON profile.id = playlist.profile_id
"#
);

// No head for a playlist the library lacks.
coven::read!(
    PlaylistPageHead(playlist: String) { empty: bool }
    record Option<BridgePlaylistHead> { summary, empty },
    r#"
    SELECT summary.*, summary.is_empty AS empty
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
    Ok(bae_members::profiles::stored_uuid("a playlist's id", &id)?.to_string())
}

pub(crate) fn position_id(id: String) -> Result<String, DbError> {
    Ok(bae_members::profiles::stored_uuid("a playlist entry's id", &id)?.to_string())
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
    BridgeMemberRef::from_core(bae_members::profiles::MemberRef {
        member: id,
        name,
        avatar_version,
    })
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
) -> coven::LiveQuery<Vec<BridgePlaylistCard>, DbError> {
    store
        .subscribe(PlaylistAddTargetsParams {})
        .process(|rows| rows.into_iter().map(|row| Ok(row.playlist.record()?)).collect())
}

pub(crate) fn subscribe_playlist_count(store: &Store, own: bool) -> coven::LiveQuery<u64, DbError> {
    if own {
        store
            .subscribe(PlaylistAddTargetCountParams {})
            .process(|rows| Ok(exactly_one::<PlaylistAddTargetCountParams, _>(rows)?.total))
    } else {
        store
            .subscribe(SidebarPlaylistCountParams {})
            .process(|rows| Ok(exactly_one::<SidebarPlaylistCountParams, _>(rows)?.total))
    }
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

// The tracks between two picks, with their places in the playlist.
coven::fragment!(
    PlaylistTracksInRange(playlist: String, anchor: String, target: String) { track_id: sql, place: sql },
    r#"
    SELECT shown.track_id, shown.place
    FROM @bae_records::records::track_list::TrackRangeIn(
        anchor: :anchor, target: :target, ordered: (SELECT listed.track_id, listed.place FROM @crate::reads::playlists::PlaylistOrdered(playlist: :playlist) AS listed)) AS shown
"#
);

coven::read!(
    PlaylistTrackRange(playlist: String, anchor: String, target: String) { track_id: String },
    r#"
    SELECT shown.track_id
    FROM @crate::reads::playlists::PlaylistTracksInRange(
        playlist: :playlist, anchor: :anchor, target: :target) AS shown
    ORDER BY shown.place
"#
);

// The tracks picked for an action, with their places in the action's order.
coven::fragment!(
    OrderedPlaylistPicks(playlist: String, picked: String) { track_id: sql, place: sql },
    r#"
    SELECT shown.track_id, shown.place
    FROM @bae_records::records::track_list::PickedTracksIn(
        picked: :picked, ordered: (SELECT listed.track_id, listed.place FROM @crate::reads::playlists::PlaylistOrdered(playlist: :playlist) AS listed)) AS shown
"#
);

coven::read!(
    PlaylistPickedTracks(playlist: String, picked: String) { track_id: String },
    r#"
    SELECT shown.track_id
    FROM @crate::reads::playlists::OrderedPlaylistPicks(playlist: :playlist, picked: :picked) AS shown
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
