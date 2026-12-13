//! The tracks an add to Up Next or to a playlist names, and playing or
//! queueing the tracks a person picked in a list.

use super::*;
use crate::types::BridgeTrackChoice;
use bae_bridge_shared::track_lists::{
    picked_tracks, picked_tracks_in_order, PickList, PickedTracksError,
};
use bae_bridge_shared::BridgeError;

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

impl AppServices {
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
                    let ordered = picked_tracks_in_order(&self.library, list, picked).await?;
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

    /// Play the tracks picked in `list` from the first the library holds.
    pub async fn play_picked_tracks(
        &self,
        list: PickList,
        track_ids: Vec<String>,
    ) -> Result<bae_playback::PlayOutcome, PickedTracksError<bae_playback::PlayError>> {
        let tracks = picked_tracks(&self.library, list, track_ids)
            .await
            .map_err(PickedTracksError::Order)?;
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
        let tracks = picked_tracks(&self.library, list, track_ids)
            .await
            .map_err(PickedTracksError::Order)?;
        self.playback_add_to_queue(tracks).await.map_err(PickedTracksError::Action)
    }

    /// Add the tracks picked in `list` to the front of Up Next, and return how
    /// many it added.
    pub async fn add_picked_next(
        &self,
        list: PickList,
        track_ids: Vec<String>,
    ) -> Result<usize, PickedTracksError<bae_playback::QueueEditError>> {
        let tracks = picked_tracks(&self.library, list, track_ids)
            .await
            .map_err(PickedTracksError::Order)?;
        self.playback_add_next(tracks).await.map_err(PickedTracksError::Action)
    }
}

/// The choice a bridge track choice names.
pub(crate) fn track_choice(choice: BridgeTrackChoice) -> Result<TrackChoice, BridgeError> {
    Ok(match choice {
        BridgeTrackChoice::Albums { album_ids } => TrackChoice::Albums(album_ids),
        BridgeTrackChoice::Picked { list, track_ids } => {
            TrackChoice::Picked(PickList::from_bridge(list)?, track_ids)
        }
        BridgeTrackChoice::Track { track_id } => TrackChoice::Track(track_id),
    })
}
