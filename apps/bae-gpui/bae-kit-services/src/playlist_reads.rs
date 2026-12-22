use std::sync::Arc;

use bae_gpui_bae_kit::{
    AppHandle, BridgeCanCreatePlaylist, BridgeError, BridgePlaylistCard,
    BridgePlaylistEntriesSnapshot, BridgePlaylistEntryRow, BridgePlaylistHead,
    BridgePlaylistHeadSnapshot, BridgePlaylistListRow,
};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{bridge_list_queries::values, KeyedDetailDelivery, KeyedDetailQuery};

use super::Library;

pub trait PlaylistReads {
    fn playlist_rows(&self) -> Arc<PulledValues<Vec<BridgePlaylistListRow>>>;
    fn playlist_add_targets(&self) -> Arc<PulledValues<Vec<BridgePlaylistCard>>>;
    fn playlist_count(&self, own: bool) -> Arc<PulledValues<u64>>;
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

impl PlaylistReads for Library<AppHandle> {
    fn playlist_rows(&self) -> Arc<PulledValues<Vec<BridgePlaylistListRow>>> {
        values!(self.handle.playlists().subscribe_playlists(), std::convert::identity)
    }

    fn playlist_add_targets(&self) -> Arc<PulledValues<Vec<BridgePlaylistCard>>> {
        values!(self.handle.playlists().subscribe_playlist_add_targets(), std::convert::identity)
    }

    fn playlist_count(&self, own: bool) -> Arc<PulledValues<u64>> {
        values!(self.handle.playlists().subscribe_playlist_count(own), std::convert::identity)
    }

    fn can_create_playlist(&self) -> Arc<PulledValues<BridgeCanCreatePlaylist>> {
        values!(self.handle.playlists().subscribe_can_create_playlist(), std::convert::identity)
    }

    fn playlist_head(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, BridgePlaylistHead>, BridgeError> {
        let source = self.handle.playlists().subscribe_playlist_head();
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
        let source = self.handle.playlists().subscribe_playlist_entries();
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
