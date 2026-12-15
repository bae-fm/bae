//! Playing a playlist.

use bae_bridge_shared::BridgeError;

use crate::BridgePlaylists;

/// Why a playlist play has no outcome to tell.
#[derive(Debug, thiserror::Error)]
pub(crate) enum PlayPlaylistError {
    #[error("couldn't read the playlist: {0}")]
    Entries(#[source] bae_store::DbError),
    #[error(transparent)]
    Play(#[from] bae_playback::PlayError),
}

impl BridgePlaylists {
    /// Play a playlist's tracks as a list in the playlist's order, from the
    /// entry `start` names or from the first, or shuffled when `shuffle`. An
    /// entry the playlist no longer holds as `start` plays nothing and
    /// answers start missing; a playlist without entries answers nothing to
    /// play.
    pub(crate) async fn play(
        &self,
        id: uuid::Uuid,
        start: Option<uuid::Uuid>,
        shuffle: bool,
    ) -> Result<bae_playback::PlayOutcome, PlayPlaylistError> {
        let entries = self
            .library
            .profiles()
            .playlist_entries(id)
            .await
            .map_err(PlayPlaylistError::Entries)?;
        let start_index = match start {
            None => 0,
            Some(position) => {
                match entries.iter().position(|entry| entry.position_id == position) {
                    Some(index) => index,
                    None => return Ok(bae_playback::PlayOutcome::StartMissing),
                }
            }
        };
        let track_ids: Vec<String> = entries.into_iter().map(|entry| entry.track_id).collect();
        let start = if shuffle {
            bae_playback::tables::TracksStart::Shuffled
        } else {
            bae_playback::tables::TracksStart::Index(start_index)
        };
        Ok(self
            .library
            .playback()
            .play_tracks(bae_records::TrackList::from(track_ids), start)
            .await?)
    }
}

impl From<PlayPlaylistError> for BridgeError {
    fn from(error: PlayPlaylistError) -> Self {
        match error {
            PlayPlaylistError::Entries(error) => error.into(),
            PlayPlaylistError::Play(error) => error.into(),
        }
    }
}
