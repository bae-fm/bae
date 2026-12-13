//! The tracks a person picks in a list: what a shift-click picks between two
//! rows, and what an action takes several picked tracks as. Core reads both
//! from the list, in the order the list shows its rows.

use super::*;
use crate::types::BridgeTrackChoice;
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

/// What an add to Up Next or to a playlist names its tracks by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrackChoice {
    /// Albums picked in the album grid, in no order.
    Albums(Vec<String>),
    /// Tracks picked in a list, in no order.
    Picked(PickList, Vec<String>),
    /// One track.
    Track(String),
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

    /// The tracks `choices` name, in the order of `choices`: the albums' in
    /// the order the album grid lists them under `sort` and
    /// `group_by_artist`, each album's primary release's in playing order,
    /// and picked tracks in the order their list shows them. An album the
    /// grid doesn't list adds nothing. The call fails when the library holds
    /// no track a choice names, and when the choices name no track at all.
    pub async fn track_ids_of_choices(
        &self,
        choices: Vec<TrackChoice>,
        sort: &[crate::types::BridgeSortCriterion],
        group_by_artist: bool,
    ) -> Result<Vec<String>, bae_app_base::LibraryError> {
        let mut track_ids = Vec::new();
        for choice in choices {
            match choice {
                TrackChoice::Albums(album_ids) => {
                    let rows = crate::reads::album_grid::album_tracks_in_browse_order(
                        self.library.store(),
                        sort,
                        album_ids,
                        group_by_artist,
                    )
                    .await?;
                    track_ids.extend(rows.into_iter().filter_map(|row| row.track_id));
                }
                TrackChoice::Picked(list, picked) => {
                    let ordered = self.picked_tracks_in_order(list, picked).await?;
                    track_ids.extend(self.held_tracks(ordered).await?);
                }
                TrackChoice::Track(track_id) => {
                    track_ids.extend(self.held_tracks(vec![track_id]).await?);
                }
            }
        }
        if track_ids.is_empty() {
            return Err(bae_app_base::LibraryError::TrackMapping(
                "the library holds no track of what was added".to_string(),
            ));
        }
        Ok(track_ids)
    }

    async fn held_tracks(
        &self,
        track_ids: Vec<String>,
    ) -> Result<Vec<String>, bae_app_base::LibraryError> {
        self.library.records().held_tracks(track_ids).await?.map_err(
            |bae_records::UnknownTrack(id)| {
                bae_app_base::LibraryError::TrackMapping(format!("no track has the ID {id}"))
            },
        )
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

/// The choice a bridge track choice names.
pub(crate) fn track_choice(choice: BridgeTrackChoice) -> Result<TrackChoice, BridgeError> {
    Ok(match choice {
        BridgeTrackChoice::Albums { album_ids } => TrackChoice::Albums(album_ids),
        BridgeTrackChoice::Picked { list, track_ids } => {
            TrackChoice::Picked(pick_list(list)?, track_ids)
        }
        BridgeTrackChoice::Track { track_id } => TrackChoice::Track(track_id),
    })
}
