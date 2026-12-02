//! The tracks a person picks in a list: what a shift-click picks between two
//! rows, and the order an action takes several picked tracks in. Core reads
//! both from the list, in the order the list shows its rows.

use super::*;
use bae_views::track_lists::{picked_in_list_order, range_between, TrackListScope};

/// The list a person picks tracks in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PickList {
    /// An album's page, which lists its tracks in their release's order.
    Release,
    /// Any other list, in its own order.
    Scope(TrackListScope),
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
    ) -> Result<Vec<String>, bae_library::LibraryError> {
        match list {
            PickList::Release => {
                Ok(self.inner.records.track_ids_between(anchor_id, target_id).await?)
            }
            PickList::Scope(scope) => {
                let listed = self.inner.views.list_track_ids(scope).await?;
                Ok(range_between(&listed, &anchor_id, &target_id))
            }
        }
    }

    /// The tracks `track_ids`, which a person picked in `list` and gave in no
    /// order, as an action takes them: each once, in the order `list` shows
    /// them, the picks it no longer shows after them in their release's order.
    pub async fn picked_tracks(
        &self,
        list: PickList,
        track_ids: Vec<String>,
    ) -> Result<bae_records::TrackList, bae_library::LibraryError> {
        match list {
            PickList::Release => Ok(bae_records::TrackList::picked(track_ids)),
            PickList::Scope(scope) => {
                let listed = self.inner.views.list_track_ids(scope).await?;
                let shown = picked_in_list_order(&listed, &track_ids);
                Ok(bae_records::TrackList::picked_in_list(track_ids, shown))
            }
        }
    }

    /// The tracks `track_ids`, picked in `list`, each once in the order an
    /// action takes them (`picked_tracks`), with a pick the library lacks
    /// first.
    pub async fn picked_tracks_in_order(
        &self,
        list: PickList,
        track_ids: Vec<String>,
    ) -> Result<Vec<String>, bae_library::LibraryError> {
        let tracks = self.picked_tracks(list, track_ids).await?;
        Ok(self.inner.records.tracks_in_order(tracks).await?)
    }
}
