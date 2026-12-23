use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeEntryPlace, BridgeError, BridgeInsertPlace, BridgeSharing, BridgeTrackList,
};
use bae_gpui_bae_kit_services::PlaylistWrites;

use crate::OwedAnswers;

#[derive(Default)]
pub struct FakePlaylistWrites {
    pub line: OwedAnswers,
    pub create: Option<Result<String, BridgeError>>,
    pub write: Option<Result<(), BridgeError>>,
}

impl FakePlaylistWrites {
    async fn write(
        self: Arc<Self>,
        name: &'static str,
        arguments: String,
    ) -> Result<(), BridgeError> {
        self.line.write_answer(name, &arguments, &self.write).await
    }
}

impl PlaylistWrites for FakePlaylistWrites {
    async fn create_of_picked(
        self: Arc<Self>,
        list: BridgeTrackList,
        name: String,
        sharing: BridgeSharing,
        track_ids: Vec<String>,
    ) -> Result<String, BridgeError> {
        let arguments = format!("{list:?}, {name}, {sharing:?}, {track_ids:?}");
        self.line.write_answer("create_of_picked", &arguments, &self.create).await
    }

    fn append_picked(
        self: Arc<Self>,
        playlist_id: String,
        list: BridgeTrackList,
        track_ids: Vec<String>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.write("append_picked", format!("{playlist_id}, {list:?}, {track_ids:?}"))
    }

    fn append_tracks(
        self: Arc<Self>,
        playlist_id: String,
        track_ids: Vec<String>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.write("append_tracks", format!("{playlist_id}, {track_ids:?}"))
    }

    fn insert_tracks(
        self: Arc<Self>,
        playlist_id: String,
        track_ids: Vec<String>,
        place: BridgeInsertPlace,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.write("insert_tracks", format!("{playlist_id}, {track_ids:?}, {place:?}"))
    }

    fn edit(
        self: Arc<Self>,
        playlist_id: String,
        name: String,
        sharing: BridgeSharing,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.write("edit", format!("{playlist_id}, {name}, {sharing:?}"))
    }

    fn remove_entry(
        self: Arc<Self>,
        playlist_id: String,
        position_id: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.write("remove_entry", format!("{playlist_id}, {position_id}"))
    }

    fn move_entry(
        self: Arc<Self>,
        playlist_id: String,
        position_id: String,
        place: BridgeEntryPlace,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.write("move_entry", format!("{playlist_id}, {position_id}, {place:?}"))
    }

    fn delete(
        self: Arc<Self>,
        playlist_id: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.write("delete", playlist_id)
    }
}
