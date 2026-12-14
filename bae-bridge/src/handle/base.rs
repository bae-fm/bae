use super::*;
use bae_bridge_shared::track_lists::PickList;

#[uniffi::export]
impl AppHandle {}

forward! { AppHandle: async this => {
    /// The tracks from `anchor_id` to `target_id`, both included, in the
    /// order `list` shows them: what a shift-click on `target_id` picks after
    /// a pick of `anchor_id`. A track that two rows show comes at its first
    /// row. When the list lacks the anchor, the method returns only the
    /// target.
    fn track_ids_between(list: bae_bridge_shared::BridgeTrackList, anchor_id: String, target_id: String) -> Vec<String> {
        bae_bridge_shared::track_lists::track_ids_between(&this.library, PickList::from_bridge(list)?, anchor_id, target_id).await.map_err(BridgeError::from)
    }

    /// The tracks a person picked in `list`, each once, in the order the
    /// list shows them, the picks it no longer shows after them in their
    /// release's order: what a drop of picked tracks puts where they land.
    fn picked_tracks_in_order(list: bae_bridge_shared::BridgeTrackList, track_ids: Vec<String>) -> Vec<String> {
        bae_bridge_shared::track_lists::picked_tracks_in_order(&this.library, PickList::from_bridge(list)?, track_ids).await.map_err(BridgeError::from)
    }

    /// The tracks `choices` name, in their order: what a drop or an add from
    /// the album grid puts in Up Next or a playlist. The albums go in the
    /// order the grid lists them under `sort_criteria` and `group_by_artist`.
    fn track_ids_of_choices(
        choices: Vec<crate::types::BridgeTrackChoice>,
        sort_criteria: Vec<bae_bridge_shared::BridgeSortCriterion>,
        group_by_artist: bool,
    ) -> Vec<String> {
        let choices = choices
            .into_iter()
            .map(crate::track_choice)
            .collect::<Result<Vec<_>, _>>()?;
        this.services
            .track_ids_of_choices(choices, &sort_criteria, group_by_artist)
            .await
            .map_err(BridgeError::from)
    }

    /// Set S3 up as the library's storage, each step coven runs written into
    /// `setup`'s stream when the app shows the setup.
    fn save_sync_config(config_data: BridgeSaveSyncConfig, setup: Option<std::sync::Arc<crate::BridgeLibrarySetup>>) -> crate::types::BridgeStorageSetup {
        let steps = crate::screens::SetupFeed::new(setup).steps();
        this.save_storage(config_data, &steps).await
    }

} }

#[cfg(test)]
#[path = "base_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "screen_pulls_tests.rs"]
mod screen_pulls_tests;
