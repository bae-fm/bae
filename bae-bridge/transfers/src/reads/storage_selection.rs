//! The releases selected in the Storage Manager list that the list holds,
//! wherever in it they sit, as one live read whose selection changes in place.
//! The inspector's read finds its release through the same fragments.

use bae_store::{DbError, Store};
use std::collections::BTreeSet;

// The releases among `selected` (a JSON array of ids) that the list under a
// filter and a search keeps, each with its album.
coven::fragment!(
    SelectedInList(selected: String, stored: Option<i64>, search: Option<String>) {
        release_id: sql,
        album_id: sql,
    },
    r#"
    SELECT entry.release_id, entry.album_id
    FROM @bae_views::fragments::ReleaseListing AS entry
    WHERE entry.release_id IN (SELECT picked.value FROM json_each(:selected) AS picked)
      AND (:stored IS NULL OR entry.stored = :stored)
      AND (:search IS NULL OR entry.album_id IN (
               SELECT found.album_id
               FROM @bae_views::album_search::AlbumsFound(pattern: :search) AS found))
"#
);

// The one release the list keeps among `selected`, when it keeps exactly one:
// no row when it keeps none or several.
#[cfg(desktop)]
coven::fragment!(
    SoleSelected(selected: String, stored: Option<i64>, search: Option<String>) {
        release_id: sql,
    },
    r#"
    SELECT MIN(listed.release_id) AS release_id
    FROM @crate::reads::storage_selection::SelectedInList(
             selected: :selected, stored: :stored, search: :search) AS listed
    HAVING COUNT(*) = 1
"#
);

// The releases among `selected` that the list keeps, with how many they are,
// what every one of them allows, whether a release's only action is Cancel,
// and, when the list keeps exactly one of them, that release with its album's
// title; no row when it keeps none.
coven::read!(
    StorageSelectionOf(selected: String, stored: Option<i64>, search: Option<String>) {
        held_release_ids: String,
        held_release_count: i64,
        sole_release_id: Option<String>,
        sole_album_title: Option<String>,
        every_can_upload: bool,
        every_can_pin: bool,
        every_can_unpin: bool,
        every_can_move_to_this_device: bool,
        any_cancel_only: bool
    }
    record Option<BridgeHeldStorageSelection> {
        release_ids: Vec<String> =
            crate::reads::storage_selection::release_ids(held_release_ids)?,
        release_count = held_release_count,
        sole: Option<crate::screens::BridgeStorageSoleRelease> =
            crate::reads::storage_selection::sole(sole_release_id, sole_album_title),
        actions: Vec<crate::types::BridgeReleaseStorageAction> =
            crate::reads::storage_selection::actions(
                every_can_upload,
                every_can_pin,
                every_can_unpin,
                every_can_move_to_this_device,
                any_cancel_only,
            ),
        cancel_only = any_cancel_only,
    },
    r#"
    SELECT json_group_array(entry.release_id ORDER BY entry.release_id) AS held_release_ids,
           COUNT(*) AS held_release_count,
           CASE WHEN COUNT(*) = 1 THEN MIN(entry.release_id) END AS sole_release_id,
           CASE WHEN COUNT(*) = 1 THEN MIN(album.title) END AS sole_album_title,
           MIN(actions.can_upload) AS every_can_upload,
           MIN(actions.can_pin) AS every_can_pin,
           MIN(actions.can_unpin) AS every_can_unpin,
           MIN(actions.can_move_to_this_device) AS every_can_move_to_this_device,
           MAX(actions.cancel_only) AS any_cancel_only
    FROM @crate::reads::storage_selection::SelectedInList(
             selected: :selected, stored: :stored, search: :search) AS entry
    CROSS JOIN @bae_transfers::storage_actions::ReleaseStorageActions AS actions
            ON actions.actions_release_id = entry.release_id
    CROSS JOIN @bae_records::records::fragments::AlbumTitle AS album
            ON album.album_id = entry.album_id
    HAVING COUNT(*) > 0
"#
);

/// The ids of the releases the list holds, from the JSON array the read
/// makes.
pub(crate) fn release_ids(ids: String) -> Result<Vec<String>, DbError> {
    serde_json::from_str(&ids)
        .map_err(|error| DbError::unreadable("the selected releases the list holds", error))
}

/// The one release the list holds among those selected, with its album's
/// title.
pub(crate) fn sole(
    release_id: Option<String>,
    album_title: Option<String>,
) -> Option<crate::screens::BridgeStorageSoleRelease> {
    Some(crate::screens::BridgeStorageSoleRelease {
        release_id: release_id?,
        album_title: album_title?,
    })
}

/// The storage actions every held release allows, in the order the screens
/// list them.
pub(crate) fn actions(
    upload: bool,
    pin: bool,
    unpin: bool,
    move_to_this_device: bool,
    cancel_only: bool,
) -> Vec<crate::types::BridgeReleaseStorageAction> {
    bae_transfers::DbStorageActionFlags { upload, pin, unpin, move_to_this_device, cancel_only }
        .list()
        .into_iter()
        .map(crate::types::BridgeReleaseStorageAction::from_core)
        .collect()
}

/// Follow which of the releases `initial` names the Storage Manager list
/// under `filter` and `search` holds; the caller sets another selection on
/// the same live query.
pub(crate) fn subscribe_storage_selection(
    store: &Store,
    scope: &crate::reads::storage_list::order::StorageScope,
    initial: BTreeSet<String>,
) -> coven::ReconfigurableLiveQuery<
    BTreeSet<String>,
    Option<crate::types::BridgeHeldStorageSelection>,
    DbError,
> {
    let (stored, search) = scope.bound();
    store
        .subscribe_reconfigurable(initial, move |selected| {
            let selected = serde_json::to_string(selected)
                .map_err(|error| DbError::encode("selected release ids", error))?;
            Ok(StorageSelectionOfParams { selected, stored, search: search.clone() })
        })
        .process(|_, rows| Ok(StorageSelectionOfRow::records(rows)?.into_iter().next()))
}

#[cfg(test)]
#[path = "storage_selection_tests.rs"]
mod tests;
