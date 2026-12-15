//! What the domains say of each release the Storage Manager lists, as the
//! manager's tests read it through the domains' fragments: where its files
//! are, the storage actions it offers, what waits in the upload queue, and
//! its entry in the download queue.

use super::LibraryManager;
use bae_transfers::DbStorageActions;
use bae_views::fragments::StoragePlace;

/// One release the Storage Manager lists, by what the domains say of it.
#[derive(Debug, Clone)]
pub(super) struct ListedRelease {
    pub(super) id: String,
    /// Where it sorts by storage.
    pub(super) place: StoragePlace,
    /// Whether its files are in storage.
    pub(super) stored: bool,
    /// Whether this device keeps every file pinned.
    pub(super) pinned: bool,
    /// The storage actions it offers and whether it is mid-transition.
    pub(super) actions: DbStorageActions,
    /// What of it waits in this device's upload queue.
    pub(super) upload: Option<bae_records::DbReleaseUpload>,
    /// Its entry in the download queue.
    pub(super) download: Option<bae_transfers::DownloadEntry>,
    /// The file whose changed original failed its move.
    pub(super) failed_move_file: Option<String>,
}

/// Every release the library lists, by album title.
pub(super) async fn listed_releases(manager: &LibraryManager) -> Vec<ListedRelease> {
    let rows =
        manager.store.read_rows(super::held_queues::ListedReleasesReadParams {}).await.unwrap();
    rows.into_iter()
        .map(|row| ListedRelease {
            id: row.release_id.clone(),
            place: StoragePlace::of_storage_order(row.place).unwrap(),
            stored: row.storage.stored().unwrap(),
            pinned: row.storage.pinned(),
            actions: row.actions.actions(),
            upload: row.storage.upload().unwrap(),
            download: row.download.as_ref().map(|queued| queued.entry().unwrap()),
            failed_move_file: row.storage.failed_move().map(|(file, _cause)| file.to_string()),
        })
        .collect()
}

/// The release `release_id`, as the library lists it.
pub(super) async fn listed_release(manager: &LibraryManager, release_id: &str) -> ListedRelease {
    listed_releases(manager)
        .await
        .into_iter()
        .find(|release| release.id == release_id)
        .expect("the release is listed")
}
