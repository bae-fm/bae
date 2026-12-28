use std::sync::Arc;

use bae_gpui_bae_kit::{
    AppHandle, BridgeCanCreatePlaylist, BridgeError, BridgePlaylistCard,
    BridgePlaylistEntriesSnapshot, BridgePlaylistEntryRow, BridgePlaylistHead,
    BridgePlaylistHeadSnapshot, BridgePlaylistListRow,
};
use bae_gpui_bae_kit_store::{pulled, PulledValues};

use crate::{bridge_list_queries::values, KeyedDetailDelivery, KeyedDetailQuery};

pub trait PlaylistReads {
    fn playlist_rows(&self) -> Arc<PulledValues<Vec<BridgePlaylistListRow>>>;
    fn playlist_add_targets(&self) -> Arc<PulledValues<Vec<BridgePlaylistCard>>>;
    fn playlists_empty(&self, own: bool) -> Arc<PulledValues<bool>>;
    fn can_create_playlist(&self) -> Arc<PulledValues<BridgeCanCreatePlaylist>>;
    fn playlist_head(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, BridgePlaylistHead>, BridgeError>;
    fn playlist_entries(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, Vec<BridgePlaylistEntryRow>>, BridgeError>;
}

impl PlaylistReads for AppHandle {
    fn playlist_rows(&self) -> Arc<PulledValues<Vec<BridgePlaylistListRow>>> {
        pulled!(self.playlists().subscribe_playlists())
    }

    fn playlist_add_targets(&self) -> Arc<PulledValues<Vec<BridgePlaylistCard>>> {
        pulled!(self.playlists().subscribe_playlist_add_targets())
    }

    fn playlists_empty(&self, own: bool) -> Arc<PulledValues<bool>> {
        pulled!(self.playlists().subscribe_playlists_empty(own))
    }

    fn can_create_playlist(&self) -> Arc<PulledValues<BridgeCanCreatePlaylist>> {
        pulled!(self.playlists().subscribe_can_create_playlist())
    }

    fn playlist_head(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, BridgePlaylistHead>, BridgeError> {
        let source = self.playlists().subscribe_playlist_head();
        source.set_id(id)?;
        let retarget = source.clone();
        Ok(KeyedDetailQuery {
            set_id: Box::new(move |id| retarget.set_id(id)),
            values: values!(source, |snapshot: BridgePlaylistHeadSnapshot| KeyedDetailDelivery {
                id: snapshot.id,
                value: snapshot.value,
            }),
        })
    }

    fn playlist_entries(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, Vec<BridgePlaylistEntryRow>>, BridgeError> {
        let source = self.playlists().subscribe_playlist_entries();
        source.set_id(id)?;
        let retarget = source.clone();
        Ok(KeyedDetailQuery {
            set_id: Box::new(move |id| retarget.set_id(id)),
            values: values!(source, |snapshot: BridgePlaylistEntriesSnapshot| {
                KeyedDetailDelivery { id: snapshot.id, value: snapshot.value }
            }),
        })
    }
}
