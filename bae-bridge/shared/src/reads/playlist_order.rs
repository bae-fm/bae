//! The order of a playlist's entries, which a shift-click on the playlist
//! page and an action on the tracks picked there read them in.

use bae_store::{DbError, Store};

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
        anchor: :anchor, target: :target, ordered: (SELECT listed.track_id, listed.place FROM @crate::reads::playlist_order::PlaylistOrdered(playlist: :playlist) AS listed)) AS shown
"#
);

coven::read!(
    PlaylistTrackRange(playlist: String, anchor: String, target: String) { track_id: String },
    r#"
    SELECT shown.track_id
    FROM @crate::reads::playlist_order::PlaylistTracksInRange(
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
        picked: :picked, ordered: (SELECT listed.track_id, listed.place FROM @crate::reads::playlist_order::PlaylistOrdered(playlist: :playlist) AS listed)) AS shown
"#
);

coven::read!(
    PlaylistPickedTracks(playlist: String, picked: String) { track_id: String },
    r#"
    SELECT shown.track_id
    FROM @crate::reads::playlist_order::OrderedPlaylistPicks(playlist: :playlist, picked: :picked) AS shown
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
#[path = "playlist_order_tests.rs"]
mod tests;
