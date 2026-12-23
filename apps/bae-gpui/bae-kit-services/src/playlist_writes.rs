use std::{future::Future, sync::Arc};

use bae_bridge_shared::BridgeTrackList;
use bae_gpui_bae_kit::{
    BridgeEntryPlace, BridgeError, BridgeInsertPlace, BridgePlaylists, BridgeSharing,
};

/// The writes that make a playlist and change one, as this device's person.
pub trait PlaylistWrites: Send + Sync + 'static {
    /// Make a playlist holding the tracks a person picked in `list`, `track_ids` in no order, in
    /// the order the list shows them, and return its id. The playlist holds the picks the library
    /// holds. A failed write leaves no playlist.
    fn create_of_picked(
        self: Arc<Self>,
        list: BridgeTrackList,
        name: String,
        sharing: BridgeSharing,
        track_ids: Vec<String>,
    ) -> impl Future<Output = Result<String, BridgeError>> + Send + 'static;
    /// Add the tracks a person picked in `list`, `track_ids` in no order, to the end of a
    /// playlist, in the order the list shows them. A failed write adds none.
    fn append_picked(
        self: Arc<Self>,
        playlist_id: String,
        list: BridgeTrackList,
        track_ids: Vec<String>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Add `track_ids` to the end of a playlist in the order given. A failed write adds none.
    fn append_tracks(
        self: Arc<Self>,
        playlist_id: String,
        track_ids: Vec<String>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Add `track_ids` at `place` in a playlist in the order given. A failed write adds none.
    fn insert_tracks(
        self: Arc<Self>,
        playlist_id: String,
        track_ids: Vec<String>,
        place: BridgeInsertPlace,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Set a playlist's name and who sees it, in one write.
    fn edit(
        self: Arc<Self>,
        playlist_id: String,
        name: String,
        sharing: BridgeSharing,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Take one entry out of a playlist.
    fn remove_entry(
        self: Arc<Self>,
        playlist_id: String,
        position_id: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Move the entry `position_id` of a playlist to `place`: beside another entry, or one place
    /// up or down.
    fn move_entry(
        self: Arc<Self>,
        playlist_id: String,
        position_id: String,
        place: BridgeEntryPlace,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Delete a playlist, on every device. Its tracks stay in the library.
    fn delete(
        self: Arc<Self>,
        playlist_id: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
}

impl PlaylistWrites for BridgePlaylists {
    fn create_of_picked(
        self: Arc<Self>,
        list: BridgeTrackList,
        name: String,
        sharing: BridgeSharing,
        track_ids: Vec<String>,
    ) -> impl Future<Output = Result<String, BridgeError>> + Send + 'static {
        self.create_playlist_of_picked(list, name, sharing, track_ids)
    }

    fn append_picked(
        self: Arc<Self>,
        playlist_id: String,
        list: BridgeTrackList,
        track_ids: Vec<String>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.append_picked_to_playlist(playlist_id, list, track_ids)
    }

    fn append_tracks(
        self: Arc<Self>,
        playlist_id: String,
        track_ids: Vec<String>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.append_tracks_to_playlist(playlist_id, track_ids)
    }

    fn insert_tracks(
        self: Arc<Self>,
        playlist_id: String,
        track_ids: Vec<String>,
        place: BridgeInsertPlace,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.insert_tracks_into_playlist(playlist_id, track_ids, place)
    }

    fn edit(
        self: Arc<Self>,
        playlist_id: String,
        name: String,
        sharing: BridgeSharing,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.edit_playlist(playlist_id, name, sharing)
    }

    fn remove_entry(
        self: Arc<Self>,
        playlist_id: String,
        position_id: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.remove_playlist_entry(playlist_id, position_id)
    }

    fn move_entry(
        self: Arc<Self>,
        playlist_id: String,
        position_id: String,
        place: BridgeEntryPlace,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.move_playlist_entry(playlist_id, position_id, place)
    }

    fn delete(
        self: Arc<Self>,
        playlist_id: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.delete_playlist(playlist_id)
    }
}
