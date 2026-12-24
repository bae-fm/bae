//! The Storage Manager's live reads on [`TransfersServices`]: its list's window,
//! its count, the position of a key in it, its selection and the transfer
//! queues are reads of their own.

use super::list_reads::{list_position, list_reads, list_window};
use super::*;

impl TransfersServices {
    /// The reads of the Storage Manager list under `sort`, `filter` and the
    /// search text `search`.
    pub fn storage_list(
        &self,
        sort: crate::types::BridgeStorageSort,
        filter: crate::types::BridgeStorageFilter,
        search: String,
    ) -> crate::lists::ListReads {
        let (window_sort, window_search) = (sort, search.clone());
        let (position_sort, position_search) = (sort, search.clone());
        list_reads(
            self,
            move |services, window| {
                services.subscribe_storage_window(&window_sort, filter, &window_search, window)
            },
            move |services, key| {
                services.subscribe_storage_position(&position_sort, filter, &position_search, key)
            },
            move |services, position| {
                let search = search.clone();
                async move {
                    crate::reads::storage_list::storage_key_at(
                        services.library.store(),
                        &sort,
                        filter,
                        &search,
                        position,
                    )
                    .await
                }
            },
        )
    }

    /// One window of the Storage Manager list under `sort`, `filter` and the
    /// search text `search`.
    pub fn subscribe_storage_window(
        &self,
        sort: &crate::types::BridgeStorageSort,
        filter: crate::types::BridgeStorageFilter,
        search: &str,
        window: bae_store::ListWindow,
    ) -> crate::lists::LiveListWindow {
        list_window(
            self.library.manager(),
            crate::reads::storage_list::subscribe_storage_window(
                self.library.store(),
                sort,
                filter,
                search,
                window,
            ),
            crate::lists::resolve_storage_window,
        )
    }

    /// How many releases the Storage Manager list holds and their files' total
    /// size, and whether the search narrows it.
    pub fn subscribe_storage_count(
        &self,
        filter: crate::types::BridgeStorageFilter,
        search: &str,
    ) -> bae_store::live_query::LiveValues<crate::lists::BridgeTransfersListCount> {
        self.library.manager().values_until_closed(
            crate::reads::storage_list::subscribe_storage_count(
                self.library.store(),
                filter,
                search,
            )
            .process(|counts| Ok(crate::lists::resolve_storage_count(counts))),
        )
    }

    /// How many releases of the Storage Manager list come before the row at
    /// `key`.
    pub fn subscribe_storage_position(
        &self,
        sort: &crate::types::BridgeStorageSort,
        filter: crate::types::BridgeStorageFilter,
        search: &str,
        key: bae_store::list_windows::OrderKey,
    ) -> bae_bridge_shared::lists::values::LiveListPosition {
        list_position(
            self.library.manager(),
            crate::reads::storage_list::subscribe_storage_position(
                self.library.store(),
                sort,
                filter,
                search,
                key,
            ),
        )
    }

    /// The rows of the releases selected in the Storage Manager list that it
    /// holds, with the storage actions every one allows. The selection starts
    /// empty, and the caller changes it on this same subscription.
    pub fn subscribe_storage_selection(
        &self,
        filter: crate::types::BridgeStorageFilter,
        search: &str,
    ) -> crate::live_reads::LiveStorageSelection {
        let scope = crate::reads::storage_list::order::StorageScope::new(filter, search);
        crate::live_reads::LiveStorageSelection::new(
            self.library.manager().until_closed(
                crate::reads::storage_selection::subscribe_storage_selection(
                    self.library.store(),
                    &scope,
                    Default::default(),
                ),
            ),
            |read, held| {
                Some(crate::screens::BridgeStorageSelection {
                    asked: read.request.iter().cloned().collect(),
                    held,
                })
            },
        )
    }

    /// The upload queue the Storage Manager shows, while it holds a file.
    pub fn subscribe_storage_upload_queue(
        &self,
    ) -> bae_store::live_query::LiveValues<Option<crate::types::BridgeUploadQueueRun>> {
        self.library.manager().values_until_closed(
            crate::reads::storage_queues::subscribe_upload_queue(self.library.store()),
        )
    }

    /// The download queue the Storage Manager shows, while it holds work.
    pub fn subscribe_storage_download_queue(
        &self,
    ) -> bae_store::live_query::LiveValues<Option<crate::types::BridgeReleaseQueueRun>> {
        self.library.manager().values_until_closed(
            crate::reads::storage_queues::subscribe_download_queue(self.library.store()),
        )
    }

    /// The export and save queue the Storage Manager shows, while it holds
    /// work.
    pub fn subscribe_storage_output_queue(
        &self,
    ) -> bae_store::live_query::LiveValues<Option<crate::types::BridgeReleaseQueueRun>> {
        self.library.manager().values_until_closed(
            crate::reads::storage_queues::subscribe_output_queue(self.library.store()),
        )
    }

    /// The reads of the phones' Releases page under `filter`.
    pub fn phone_release_list(
        &self,
        filter: crate::screens::BridgePhoneReleaseFilter,
    ) -> crate::lists::ListReads {
        list_reads(
            self,
            move |services, window| services.subscribe_phone_release_window(filter, window),
            move |services, key| services.subscribe_phone_release_position(filter, key),
            move |services, position| async move {
                crate::reads::phone_releases::phone_release_key_at(
                    services.library.store(),
                    filter,
                    position,
                )
                .await
            },
        )
    }

    /// One window of the phones' Releases page under `filter`.
    pub fn subscribe_phone_release_window(
        &self,
        filter: crate::screens::BridgePhoneReleaseFilter,
        window: bae_store::ListWindow,
    ) -> crate::lists::LiveListWindow {
        list_window(
            self.library.manager(),
            crate::reads::phone_releases::subscribe_phone_release_window(
                self.library.store(),
                filter,
                window,
            ),
            |read| {
                crate::lists::ListWindowValue::of(read, |rows| {
                    crate::lists::ListRows::PhoneReleases { rows }
                })
            },
        )
    }

    /// How many releases the phones' Releases page shows under `filter` and
    /// their files' total size.
    pub fn subscribe_phone_release_count(
        &self,
        filter: crate::screens::BridgePhoneReleaseFilter,
    ) -> bae_store::live_query::LiveValues<crate::lists::BridgeTransfersListCount> {
        self.library.manager().values_until_closed(
            crate::reads::phone_releases::subscribe_phone_release_counts(
                self.library.store(),
                filter,
            )
            .process(|counts| Ok(crate::lists::resolve_phone_release_count(counts))),
        )
    }

    /// How many releases of the phones' Releases page under `filter` come
    /// before the row at `key`.
    pub fn subscribe_phone_release_position(
        &self,
        filter: crate::screens::BridgePhoneReleaseFilter,
        key: bae_store::list_windows::OrderKey,
    ) -> bae_bridge_shared::lists::values::LiveListPosition {
        list_position(
            self.library.manager(),
            crate::reads::phone_releases::subscribe_phone_release_position(
                self.library.store(),
                filter,
                key,
            ),
        )
    }

    /// The releases the Storage Manager list under `sort`, `filter` and the
    /// `search` text shows from the release `from` to the release `to`.
    pub async fn storage_ids_between(
        &self,
        sort: &crate::types::BridgeStorageSort,
        filter: crate::types::BridgeStorageFilter,
        search: &str,
        from: &str,
        to: &str,
    ) -> Result<Vec<String>, bae_store::DbError> {
        crate::reads::storage_list::storage_ids_between(
            self.library.store(),
            sort,
            filter,
            search,
            from,
            to,
        )
        .await
    }

    /// The release an arrow key picks in the Storage Manager list under
    /// `sort`, `filter` and the `search` text, from the releases
    /// `release_ids`.
    pub async fn storage_release_beside(
        &self,
        sort: &crate::types::BridgeStorageSort,
        filter: crate::types::BridgeStorageFilter,
        search: &str,
        release_ids: &[String],
        top: u64,
        upward: bool,
    ) -> Result<Option<crate::types::BridgeStorageListRelease>, bae_store::DbError> {
        crate::reads::storage_list::storage_release_beside(
            self.library.store(),
            sort,
            filter,
            search,
            release_ids,
            top,
            upward,
        )
        .await
    }

    /// What Shift with an arrow key changes in the Storage Manager list under
    /// `sort`, `filter` and the `search` text: the release
    /// [`Self::storage_release_beside`] picks, the releases from `anchor` to
    /// it, and the release the key leaves.
    #[expect(
        clippy::too_many_arguments,
        reason = "the list's sort, filter and search, and what the key moves from"
    )]
    pub async fn storage_extend_beside(
        &self,
        sort: &crate::types::BridgeStorageSort,
        filter: crate::types::BridgeStorageFilter,
        search: &str,
        release_ids: &[String],
        anchor: Option<&str>,
        top: u64,
        upward: bool,
    ) -> Result<Option<crate::types::BridgeStorageListExtension>, bae_store::DbError> {
        crate::reads::storage_list::storage_extend_beside(
            self.library.store(),
            sort,
            filter,
            search,
            release_ids,
            anchor,
            top,
            upward,
        )
        .await
    }

    /// Where the Storage Manager list under `sort`, `filter` and the `search`
    /// text shows the release `release_id`.
    pub async fn storage_release_position(
        &self,
        sort: &crate::types::BridgeStorageSort,
        filter: crate::types::BridgeStorageFilter,
        search: &str,
        release_id: &str,
    ) -> Result<Option<u64>, bae_store::DbError> {
        crate::reads::storage_list::storage_release_position(
            self.library.store(),
            sort,
            filter,
            search,
            release_id,
        )
        .await
    }

    /// Every release the Storage Manager list under `filter` and the `search`
    /// text shows.
    pub async fn storage_ids(
        &self,
        filter: crate::types::BridgeStorageFilter,
        search: &str,
    ) -> Result<Vec<String>, bae_store::DbError> {
        crate::reads::storage_list::storage_ids(self.library.store(), filter, search).await
    }
}
