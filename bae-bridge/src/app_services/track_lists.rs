//! The tracks a person picks in a list: what a shift-click picks between two
//! rows, and what an action takes several picked tracks as. Core reads both
//! from the list, in the order the list shows its rows.

use super::*;
use bae_bridge_shared::{BridgeError, BridgeTrackList};
use bae_views::track_lists::TrackListScope;

/// The list a person picks tracks in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PickList {
    /// An album's page, which lists its tracks in their release's order.
    Release,
    /// A playlist in its entry order.
    Playlist { playlist_id: String },
    /// Any other list, in its own order.
    Scope(TrackListScope),
}

/// Why an action on picked tracks failed: reading the picks in the list's
/// order, or the action itself.
#[derive(Debug)]
pub enum PickedTracksError<E> {
    Order(bae_app_base::LibraryError),
    Action(E),
}

impl AppServices {
    /// The tracks from `anchor_id` to `target_id`, both included, in the order
    /// `list` shows them: what a shift-click on `target_id` picks after a
    /// pick of `anchor_id`. A track that two rows show comes at its first row.
    /// The call returns only the target when the list lacks the anchor, and
    /// no track when the list lacks the target.
    pub async fn track_ids_between(
        &self,
        list: PickList,
        anchor_id: String,
        target_id: String,
    ) -> Result<Vec<String>, bae_app_base::LibraryError> {
        match list {
            PickList::Release => {
                Ok(self.library.records().track_ids_between(anchor_id, target_id).await?)
            }
            PickList::Playlist { playlist_id } => {
                Ok(crate::reads::playlists::playlist_track_range(
                    self.library.store(),
                    playlist_id,
                    anchor_id,
                    target_id,
                )
                .await?)
            }
            PickList::Scope(scope) => {
                Ok(self.library.views().list_track_range(scope, anchor_id, target_id).await?)
            }
        }
    }

    /// The tracks `track_ids`, which a person picked in `list` and gave in no
    /// order, each once in the order an action takes them: the order `list`
    /// shows them, the picks it does not show after them in their release's
    /// order, and a pick the library lacks first.
    pub async fn picked_tracks_in_order(
        &self,
        list: PickList,
        track_ids: Vec<String>,
    ) -> Result<Vec<String>, bae_app_base::LibraryError> {
        match list {
            PickList::Release => {
                Ok(self.library.records().picked_tracks_in_order(track_ids).await?)
            }
            PickList::Playlist { playlist_id } => {
                Ok(crate::reads::playlists::playlist_picked_tracks(
                    self.library.store(),
                    playlist_id,
                    track_ids,
                )
                .await?)
            }
            PickList::Scope(scope) => {
                Ok(self.library.views().list_picked_tracks(scope, track_ids).await?)
            }
        }
    }

    /// `picked_tracks_in_order`, as the list an action names its tracks by.
    async fn picked_tracks(
        &self,
        list: PickList,
        track_ids: Vec<String>,
    ) -> Result<bae_records::TrackList, bae_app_base::LibraryError> {
        match list {
            PickList::Release => {
                Ok(bae_records::TrackList::Picked(track_ids.into_iter().collect()))
            }
            list => Ok(bae_records::TrackList::PickedInList(
                self.picked_tracks_in_order(list, track_ids).await?,
            )),
        }
    }

    /// Play the tracks picked in `list` from the first the library holds.
    pub async fn play_picked_tracks(
        &self,
        list: PickList,
        track_ids: Vec<String>,
    ) -> Result<bae_playback::PlayOutcome, PickedTracksError<bae_playback::PlayError>> {
        let tracks = self.picked_tracks(list, track_ids).await.map_err(PickedTracksError::Order)?;
        self.playback_play_tracks(tracks, bae_playback::tables::TracksStart::Index(0))
            .await
            .map_err(PickedTracksError::Action)
    }

    /// Add the tracks picked in `list` to the end of Up Next, and return how
    /// many it added.
    pub async fn add_picked_to_queue(
        &self,
        list: PickList,
        track_ids: Vec<String>,
    ) -> Result<usize, PickedTracksError<bae_playback::QueueEditError>> {
        let tracks = self.picked_tracks(list, track_ids).await.map_err(PickedTracksError::Order)?;
        self.playback_add_to_queue(tracks).await.map_err(PickedTracksError::Action)
    }

    /// Add the tracks picked in `list` to the front of Up Next, and return how
    /// many it added.
    pub async fn add_picked_next(
        &self,
        list: PickList,
        track_ids: Vec<String>,
    ) -> Result<usize, PickedTracksError<bae_playback::QueueEditError>> {
        let tracks = self.picked_tracks(list, track_ids).await.map_err(PickedTracksError::Order)?;
        self.playback_add_next(tracks).await.map_err(PickedTracksError::Action)
    }

    /// Make a playlist holding the tracks picked in `list`.
    pub async fn create_playlist_of_picked(
        &self,
        list: PickList,
        name: &str,
        sharing: bae_members::profiles::Sharing,
        track_ids: Vec<String>,
    ) -> Result<uuid::Uuid, PickedTracksError<bae_members::collections::CollectionError>> {
        let tracks = self.picked_tracks(list, track_ids).await.map_err(PickedTracksError::Order)?;
        self.create_playlist(name, sharing, tracks).await.map_err(PickedTracksError::Action)
    }

    /// Add the tracks picked in `list` to the end of the playlist `playlist`.
    pub async fn append_picked_to_playlist(
        &self,
        playlist: uuid::Uuid,
        list: PickList,
        track_ids: Vec<String>,
    ) -> Result<(), PickedTracksError<bae_members::collections::CollectionError>> {
        let tracks = self.picked_tracks(list, track_ids).await.map_err(PickedTracksError::Order)?;
        self.append_playlist_entries(playlist, tracks).await.map_err(PickedTracksError::Action)
    }
}

/// The list core reads the picked tracks in, as the app names it.
pub(crate) fn pick_list(list: BridgeTrackList) -> Result<PickList, BridgeError> {
    use bae_views::track_lists::TrackListScope;
    let scope = match list {
        BridgeTrackList::Release => return Ok(PickList::Release),
        BridgeTrackList::Playlist { playlist_id } => return Ok(PickList::Playlist { playlist_id }),
        BridgeTrackList::UpNext => TrackListScope::UpNext,
        BridgeTrackList::Upcoming => TrackListScope::Upcoming,
        BridgeTrackList::History { member } => {
            TrackListScope::History(crate::BridgeList::history_filter(member)?)
        }
        BridgeTrackList::Search { query } => TrackListScope::Search(
            crate::BridgeList::search_query(&query)
                .ok_or_else(|| BridgeError::config("a blank search lists no tracks"))?,
        ),
        BridgeTrackList::Work { work_id } => TrackListScope::Work { work_id },
        BridgeTrackList::ComposerCredits { person_id } => {
            TrackListScope::ComposerCredits { person_id }
        }
    };
    Ok(PickList::Scope(scope))
}

impl<E> From<crate::PickedTracksError<E>> for BridgeError
where
    BridgeError: From<E>,
{
    fn from(error: crate::PickedTracksError<E>) -> Self {
        match error {
            crate::PickedTracksError::Order(error) => error.into(),
            crate::PickedTracksError::Action(error) => error.into(),
        }
    }
}
