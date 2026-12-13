//! The tracks a person picks in a list: what a shift-click picks between two
//! rows, and what an action takes several picked tracks as. Core reads both
//! from the list, in the order the list shows its rows.

use bae_app_base::OpenLibrary;
use bae_views::track_lists::TrackListScope;

use crate::{BridgeError, BridgeTrackList};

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

impl PickList {
    /// The list core reads the picked tracks in, as the app names it.
    pub fn from_bridge(list: BridgeTrackList) -> Result<Self, BridgeError> {
        let scope = match list {
            BridgeTrackList::Release => return Ok(Self::Release),
            BridgeTrackList::Playlist { playlist_id } => return Ok(Self::Playlist { playlist_id }),
            BridgeTrackList::UpNext => TrackListScope::UpNext,
            BridgeTrackList::Upcoming => TrackListScope::Upcoming,
            BridgeTrackList::History { member } => {
                TrackListScope::History(crate::from_app::history_filter(member)?)
            }
            BridgeTrackList::Search { query } => TrackListScope::Search(
                bae_views::LibrarySearchQuery::parse(&query)
                    .ok_or_else(|| BridgeError::config("a blank search lists no tracks"))?,
            ),
            BridgeTrackList::Work { work_id } => TrackListScope::Work { work_id },
            BridgeTrackList::ComposerCredits { person_id } => {
                TrackListScope::ComposerCredits { person_id }
            }
        };
        Ok(Self::Scope(scope))
    }
}

/// Why an action on picked tracks failed: reading the picks in the list's
/// order, or the action itself.
#[derive(Debug)]
pub enum PickedTracksError<E> {
    Order(bae_app_base::LibraryError),
    Action(E),
}

impl<E> From<PickedTracksError<E>> for BridgeError
where
    BridgeError: From<E>,
{
    fn from(error: PickedTracksError<E>) -> Self {
        match error {
            PickedTracksError::Order(error) => error.into(),
            PickedTracksError::Action(error) => error.into(),
        }
    }
}

/// The tracks from `anchor_id` to `target_id`, both included, in the order
/// `list` shows them: what a shift-click on `target_id` picks after a pick of
/// `anchor_id`. A track that two rows show comes at its first row. The call
/// returns only the target when the list lacks the anchor, and no track when
/// the list lacks the target.
pub async fn track_ids_between(
    library: &OpenLibrary,
    list: PickList,
    anchor_id: String,
    target_id: String,
) -> Result<Vec<String>, bae_app_base::LibraryError> {
    match list {
        PickList::Release => Ok(library.records().track_ids_between(anchor_id, target_id).await?),
        PickList::Playlist { playlist_id } => {
            Ok(crate::reads::playlist_order::playlist_track_range(
                library.store(),
                playlist_id,
                anchor_id,
                target_id,
            )
            .await?)
        }
        PickList::Scope(scope) => {
            Ok(library.views().list_track_range(scope, anchor_id, target_id).await?)
        }
    }
}

/// The tracks `track_ids`, which a person picked in `list` and gave in no
/// order, each once in the order an action takes them: the order `list` shows
/// them, the picks it does not show after them in their release's order, and
/// a pick the library lacks first.
pub async fn picked_tracks_in_order(
    library: &OpenLibrary,
    list: PickList,
    track_ids: Vec<String>,
) -> Result<Vec<String>, bae_app_base::LibraryError> {
    match list {
        PickList::Release => Ok(library.records().picked_tracks_in_order(track_ids).await?),
        PickList::Playlist { playlist_id } => {
            Ok(crate::reads::playlist_order::playlist_picked_tracks(
                library.store(),
                playlist_id,
                track_ids,
            )
            .await?)
        }
        PickList::Scope(scope) => Ok(library.views().list_picked_tracks(scope, track_ids).await?),
    }
}

/// [`picked_tracks_in_order`], as the list an action names its tracks by.
pub async fn picked_tracks(
    library: &OpenLibrary,
    list: PickList,
    track_ids: Vec<String>,
) -> Result<bae_records::TrackList, bae_app_base::LibraryError> {
    match list {
        PickList::Release => Ok(bae_records::TrackList::Picked(track_ids.into_iter().collect())),
        list => Ok(bae_records::TrackList::PickedInList(
            picked_tracks_in_order(library, list, track_ids).await?,
        )),
    }
}
