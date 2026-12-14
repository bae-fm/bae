//! The live subscriptions the apps open through the transfers area.

use std::sync::Arc;

use crate::lists::BridgeTransfersList;
use crate::types::BridgeStorageFilter;
use crate::BridgeTransfers;

#[uniffi::export]
impl BridgeTransfers {
    /// Read `list` through its view, which keeps one live window of the list
    /// around the rows from position `first` to position `last` on screen,
    /// and moves it as the screen reports other rows.
    pub fn subscribe_list_view(
        &self,
        list: BridgeTransfersList,
        first: u64,
        last: u64,
    ) -> Arc<crate::TransfersListViewSubscription> {
        let services = &self.services;
        let reads = match list {
            BridgeTransfersList::Downloads => services.download_list(),
            BridgeTransfersList::Storage { sort, filter, search } => {
                services.storage_list(sort, filter, search)
            }
            BridgeTransfersList::PhoneReleases { filter } => services.phone_release_list(filter),
        };
        crate::screens::list_view(
            services
                .open_list_view(reads, bae_bridge_shared::lists::view::Visible::new(first, last)),
            self.runtime.clone(),
        )
    }

    /// Read live how many rows `list` has, with the values its count carries
    /// (`BridgeTransfersListCountExtra`).
    pub fn subscribe_list_count(
        &self,
        list: BridgeTransfersList,
    ) -> Arc<crate::TransfersListCountSubscription> {
        let live = match list {
            BridgeTransfersList::Downloads => self.services.subscribe_download_count(),
            BridgeTransfersList::Storage { filter, search, .. } => {
                self.services.subscribe_storage_count(filter, &search)
            }
            BridgeTransfersList::PhoneReleases { filter } => {
                self.services.subscribe_phone_release_count(filter)
            }
        };
        crate::screens::list_count(live, self.runtime.clone())
    }

    /// How many downloads are in each phase, and whether the queue is
    /// paused, now and after each change.
    pub fn subscribe_download_counts(&self) -> std::sync::Arc<crate::DownloadCountsSubscription> {
        crate::screens::download_counts(
            self.services.subscribe_download_counts(),
            self.runtime.clone(),
        )
    }

    /// Whether the person paused uploads now, then each time that changes.
    pub fn subscribe_uploads_paused(&self) -> std::sync::Arc<crate::UploadsPausedSubscription> {
        crate::screens::uploads_paused(
            self.services.subscribe_uploads_paused(),
            self.runtime.clone(),
        )
    }

    /// Whether files move only on unmetered networks now, then each time
    /// that changes.
    pub fn subscribe_unmetered_only(&self) -> std::sync::Arc<crate::UnmeteredOnlySubscription> {
        crate::screens::unmetered_only(
            self.services.subscribe_unmetered_only(),
            self.runtime.clone(),
        )
    }

    /// Read live the rows of the selected releases that the Storage Manager
    /// list holds under `filter` and `search`, and the storage actions all of
    /// them allow. The read has no selection until `set_selected` names one.
    pub fn subscribe_storage_selection(
        &self,
        filter: BridgeStorageFilter,
        search: String,
    ) -> Arc<crate::StorageSelectionSubscription> {
        crate::screens::storage_selection(
            self.services.subscribe_storage_selection(filter, &search),
            self.runtime.clone(),
        )
    }

    /// The upload queue the Storage Manager shows, while it holds a file.
    pub fn subscribe_storage_upload_queue(&self) -> Arc<crate::StorageUploadQueueSubscription> {
        crate::screens::storage_upload_queue(
            self.services.subscribe_storage_upload_queue(),
            self.runtime.clone(),
        )
    }

    /// The download queue the Storage Manager shows, while it holds work.
    pub fn subscribe_storage_download_queue(&self) -> Arc<crate::StorageDownloadQueueSubscription> {
        crate::screens::storage_download_queue(
            self.services.subscribe_storage_download_queue(),
            self.runtime.clone(),
        )
    }

    /// The export and save queue the Storage Manager shows, while it holds
    /// work.
    pub fn subscribe_storage_output_queue(&self) -> Arc<crate::StorageOutputQueueSubscription> {
        crate::screens::storage_output_queue(
            self.services.subscribe_storage_output_queue(),
            self.runtime.clone(),
        )
    }
}

#[cfg(desktop)]
#[uniffi::export]
impl BridgeTransfers {
    /// The Storage Manager inspector's read of one release, showing nothing
    /// until `set_id`.
    pub fn subscribe_storage_inspector(&self) -> Arc<crate::StorageInspectorSubscription> {
        crate::screens::storage_inspector(
            self.services.subscribe_storage_inspector(),
            self.runtime.clone(),
        )
    }

    /// The Storage Manager inspector's read of one release file, for its
    /// file details, showing nothing until `set_id`.
    pub fn subscribe_storage_file(&self) -> Arc<crate::StorageFileSubscription> {
        crate::screens::storage_file(self.services.subscribe_storage_file(), self.runtime.clone())
    }
}
