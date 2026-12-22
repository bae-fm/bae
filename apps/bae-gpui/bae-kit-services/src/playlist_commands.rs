use std::future::Future;

use bae_bridge_shared::BridgeTrackList;
use bae_gpui_bae_kit::{
    AppHandle, BridgeEntryPlace, BridgeError, BridgeInsertPlace, BridgeSharing,
};

use super::Library;

#[derive(Debug)]
pub struct PlaylistCreate {
    pub name: String,
    pub sharing: BridgeSharing,
    pub tracks: Vec<String>,
    pub source: Option<BridgeTrackList>,
}

#[derive(Debug)]
pub enum PlaylistEdit {
    AppendPicked { source: BridgeTrackList, tracks: Vec<String> },
    Append(Vec<String>),
    Insert { tracks: Vec<String>, place: BridgeInsertPlace },
    Move { position: String, place: BridgeEntryPlace },
    Remove(String),
    Edit { name: String, sharing: BridgeSharing },
    Delete,
}

pub trait PlaylistCommands {
    fn create_playlist(
        &self,
        create: PlaylistCreate,
    ) -> impl Future<Output = Result<String, BridgeError>>;
    fn edit_playlist(
        &self,
        playlist: String,
        edit: PlaylistEdit,
    ) -> impl Future<Output = Result<(), BridgeError>>;
}

impl PlaylistCommands for Library<AppHandle> {
    async fn create_playlist(&self, create: PlaylistCreate) -> Result<String, BridgeError> {
        let playlists = self.handle.playlists();
        let PlaylistCreate { name, sharing, tracks, source } = create;
        match source {
            Some(source) => {
                playlists.create_playlist_of_picked(source, name, sharing, tracks).await
            }
            None => playlists.create_playlist(name, sharing, tracks).await,
        }
    }

    async fn edit_playlist(&self, playlist: String, edit: PlaylistEdit) -> Result<(), BridgeError> {
        let playlists = self.handle.playlists();
        match edit {
            PlaylistEdit::AppendPicked { source, tracks } => {
                playlists.append_picked_to_playlist(playlist, source, tracks).await
            }
            PlaylistEdit::Append(tracks) => {
                playlists.append_tracks_to_playlist(playlist, tracks).await
            }
            PlaylistEdit::Insert { tracks, place } => {
                playlists.insert_tracks_into_playlist(playlist, tracks, place).await
            }
            PlaylistEdit::Move { position, place } => {
                playlists.move_playlist_entry(playlist, position, place).await
            }
            PlaylistEdit::Remove(position) => {
                playlists.remove_playlist_entry(playlist, position).await
            }
            PlaylistEdit::Edit { name, sharing } => {
                playlists.edit_playlist(playlist, name, sharing).await
            }
            PlaylistEdit::Delete => playlists.delete_playlist(playlist).await,
        }
    }
}
