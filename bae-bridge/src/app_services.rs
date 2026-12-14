/// Why switching a metadata source on or off failed: the preference was
/// refused or could not be written, or the searches asking the source could
/// not be closed after it was.
#[derive(Debug, thiserror::Error)]
pub enum MetadataSourceSwitchError {
    #[error(transparent)]
    Preference(#[from] bae_preferences::PreferencesError),
    #[error(transparent)]
    Searches(#[from] bae_app_base::LibraryError),
}

/// The apps' library service: the calls the apps make on the open library.
#[derive(Clone)]
pub struct AppServices {
    library: bae_app_base::OpenLibrary,
}

impl std::fmt::Debug for AppServices {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppServices").field("library", &self.library).finish()
    }
}

impl AppServices {
    pub fn new(library: bae_app_base::OpenLibrary) -> Self {
        AppServices { library }
    }

    /// Close the library these calls go to, as the composition root closes
    /// it, for a test that holds only this service.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn close_for_test(&self) -> Result<(), bae_app_base::LibraryError> {
        self.library.close().await
    }

    /// The part of the preferences `part` takes: the first value at once,
    /// then one after each write that changes it.
    pub fn follow_preferences<T: Clone + PartialEq + Send + 'static>(
        &self,
        part: impl Fn(bae_preferences::Preferences) -> T + Send + Sync + 'static,
    ) -> bae_store::live_query::LiveValues<T> {
        self.library.manager().follow_preferences(part)
    }

    delegate_async!(manager, preferences => preferences() -> Result<bae_preferences::Preferences, bae_store::DbError>);

    delegate_sync!(manager, library_path => library_path() -> std::path::PathBuf);

    delegate_sync!(store, store_id => store_id() -> coven::StoreId);
    /// Register the platform's artwork analyzer, which extraction reads
    /// barcodes and text off a candidate's images with.
    #[cfg(desktop)]
    pub fn extraction_register_analyzer(
        &self,
        analyzer: std::sync::Arc<dyn bae_import::extraction::ArtworkAnalyzer>,
    ) {
        self.library.import().register_artwork_analyzer(analyzer);
    }

    delegate_sync!(store, trigger_sync => sync_now() -> ());

    delegate_lib!(store, release_memory => release_memory() -> ());

    /// Returns once coven's sync state says another installation uses this
    /// device's id and this copy is the one behind, with the edits and files
    /// this copy had not sent. Fails as cancelled when the library closes
    /// first.
    pub async fn copy_behind(
        &self,
    ) -> Result<coven::UnsentWork, bae_store::live_query::LiveQueryError> {
        self.library.manager().copy_behind().await
    }

    delegate_async!(manager, retry_now => retry_now() -> Result<impl std::future::Future<Output = bae_sync_status::SyncRetryOutcome> + Send + 'static, bae_app_base::LibraryError>);

    delegate_async!(manager, reconnect_sync => reconnect_sync() -> Result<(), bae_app_base::LibraryError>);

    delegate_sync!(store, cancel_storage_setup => cancel_storage_setup() -> coven::SetupCancellation);

    pub async fn dismiss_undone_storage_setup(
        &self,
        operation: coven::OperationId,
    ) -> Result<(), bae_app_base::LibraryError> {
        Ok(self.library.sync_status().acknowledge_undone_storage_setup(operation).await?)
    }

    /// A library image's bytes, a cover's copy picked by `pixels`, the
    /// longer edge of the slot that draws it.
    pub async fn read_image_bytes(
        &self,
        image: &bae_records::ImageRef,
        pixels: Option<u32>,
    ) -> Result<Option<Vec<u8>>, bae_records::ImageReadError> {
        self.library.records().read_image_bytes(image, pixels, self.library.files()).await
    }

    delegate_async!(manager, read_gallery_bytes => read_gallery_bytes(release_id: &str, source: &bae_records::GallerySource, pixels: u32) -> Result<Vec<u8>, bae_app_base::LibraryError>);

    delegate_async!(manager, clear_cache => clear_cache() -> Result<(), bae_app_base::LibraryError>);
    delegate_async!(manager, set_cache_limit => set_cache_limit(limit: bae_records::CacheLimit) -> Result<(), bae_app_base::LibraryError>);
    delegate_async!(manager, delete_data_from_before_reset => delete_data_from_before_reset() -> Result<(), bae_app_base::LibraryError>);
    delegate_values_of!(manager, subscribe_device_storage => subscribe_device_storage() -> bae_app_base::DeviceStorage);
    delegate_async!(sync_status, use_access_key => use_access_key(access_key_id: String, secret_access_key: coven::SecretText, cancel: &tokio::sync::watch::Receiver<bool>) -> bae_sync_status::AccessKeyOutcome);

    /// Set S3 up as the library's storage, telling `steps` each step coven
    /// runs.
    pub async fn save_s3_config(
        &self,
        data: bae_sync_status::S3ConfigData,
        steps: bae_store::StorageSetupSteps<'_>,
    ) -> Result<coven::StorageSetup, bae_app_base::LibraryError> {
        let setup = self.library.sync_status().save_s3_config(data, steps).await?;
        self.library.diagnostics().event(bae_diagnostics::TelemetryEvent::CloudProviderConnected {
            provider: coven::CloudProvider::S3,
        });
        Ok(setup)
    }

    delegate_async!(transfers, retry_outbox_now => retry_outbox_now() -> Result<(), bae_transfers::TransferError>);
    delegate_async!(transfers, cancel_release_transition => cancel_release_transition(release_id: &str) -> Result<(), bae_transfers::TransferError>);
    delegate_lib!(store, set_sync_paused => set_uploads_paused(paused: bool) -> ());
    delegate_lib!(store, set_unmetered_only => set_unmetered_only(unmetered_only: bool) -> ());
    pub async fn use_cloudkit(
        &self,
        steps: bae_store::StorageSetupSteps<'_>,
    ) -> Result<coven::StorageSetup, bae_app_base::LibraryError> {
        let setup = self.library.sync_status().use_cloudkit(steps).await?;
        self.library.diagnostics().event(bae_diagnostics::TelemetryEvent::CloudProviderConnected {
            provider: coven::CloudProvider::CloudKit,
        });
        Ok(setup)
    }

    delegate_lib!(#[cfg(feature = "oauth-providers")] sync_status, sign_in => sign_in(provider: coven::CloudProvider) -> ());

    /// Sign in again to the account the library's storage location needs, and
    /// reconnect the location with the new sign-in.
    #[cfg(feature = "oauth-providers")]
    pub async fn sign_in_again(
        &self,
        steps: bae_store::StorageSetupSteps<'_>,
    ) -> Result<coven::StorageSetup, bae_app_base::LibraryError> {
        let provider =
            self.library.store().storage_config().await?.map(|storage| storage.provider());
        let setup = self.library.sync_status().sign_in_again(steps).await?;
        if let Some(provider) = provider {
            self.library
                .diagnostics()
                .event(bae_diagnostics::TelemetryEvent::CloudProviderConnected { provider });
        }
        Ok(setup)
    }

    /// Set up the OAuth provider `storage` names as the library's storage.
    #[cfg(feature = "oauth-providers")]
    pub async fn setup_oauth_storage(
        &self,
        storage: coven::StorageConfig,
        steps: bae_store::StorageSetupSteps<'_>,
    ) -> Result<coven::StorageSetup, bae_app_base::LibraryError> {
        let provider = storage.provider();
        let setup = self.library.sync_status().setup_oauth_storage(storage, steps).await?;
        self.library
            .diagnostics()
            .event(bae_diagnostics::TelemetryEvent::CloudProviderConnected { provider });
        Ok(setup)
    }

    delegate_lib!(#[cfg(feature = "oauth-providers")] store, onedrive_root => onedrive_root() -> coven::StorageFolder);

    delegate_lib!(#[cfg(feature = "oauth-providers")] store, onedrive_folders => onedrive_folders(parent: &coven::StorageConfig) -> Vec<coven::StorageFolder>);

    delegate_lib!(#[cfg(feature = "oauth-providers")] store, create_onedrive_folder => create_onedrive_folder(parent: &coven::StorageConfig, name: &str) -> coven::StorageFolder);

    delegate_lib!(#[cfg(feature = "oauth-providers")] store, dropbox_shared_folders => dropbox_shared_folders() -> Vec<coven::StorageFolder>);

    delegate_lib!(#[cfg(feature = "oauth-providers")] store, create_dropbox_shared_folder => create_dropbox_shared_folder(name: &str) -> coven::StorageFolder);
    delegate_async!(#[cfg(desktop)] release_editor, apply_release_metadata_user_edit => apply_release_metadata_user_edit(release_id: &str, edit: &bae_import::ReleaseMetadataEdit) -> Result<(), bae_import::ReleaseEditError>);

    delegate_async!(#[cfg(desktop)] release_editor, change_release_pressing_fact => change_release_pressing_fact(release_id: &str, edit: bae_import::PressingFactEdit) -> Result<(), bae_import::ReleaseEditError>);

    // The sync status, what the activity indicator shows and each line of the
    // Activity panel, each its own live query.
    pub fn subscribe_sync_status(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgeSyncStatusSnapshot> {
        self.library.manager().values_until_closed(
            crate::reads::sync_status::subscribe_sync_status(self.library.store()),
        )
    }

    pub fn subscribe_sync_indicator(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgeSyncIndicator> {
        self.library.manager().values_until_closed(
            crate::reads::sync_activity::subscribe_sync_indicator(self.library.store()),
        )
    }

    pub fn subscribe_syncing(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgeSyncing> {
        self.library.manager().values_until_closed(crate::reads::sync_activity::subscribe_syncing(
            self.library.store(),
        ))
    }

    pub fn subscribe_uploading_line(
        &self,
    ) -> bae_store::live_query::LiveValues<Option<crate::types::BridgeUploadQueueActivity>> {
        self.library.manager().values_until_closed(
            crate::reads::sync_activity::subscribe_uploading_line(self.library.store()),
        )
    }

    pub fn subscribe_pinning_line(
        &self,
    ) -> bae_store::live_query::LiveValues<Option<crate::types::BridgeDownloadQueueActivity>> {
        self.subscribe_download_line(bae_transfers::DownloadKind::Pin)
    }

    pub fn subscribe_moving_to_this_device_line(
        &self,
    ) -> bae_store::live_query::LiveValues<Option<crate::types::BridgeDownloadQueueActivity>> {
        self.subscribe_download_line(bae_transfers::DownloadKind::MoveToThisDevice)
    }

    fn subscribe_download_line(
        &self,
        kind: bae_transfers::DownloadKind,
    ) -> bae_store::live_query::LiveValues<Option<crate::types::BridgeDownloadQueueActivity>> {
        self.library.manager().values_until_closed(
            crate::reads::sync_activity::subscribe_download_line(self.library.store(), kind),
        )
    }

    /// Whether the person paused uploads: the first value at once, then one
    /// after each change.
    pub fn subscribe_uploads_paused(&self) -> bae_store::live_query::LiveValues<bool> {
        self.library.manager().values_until_closed(self.library.store().subscribe_uploads_paused())
    }

    /// Whether files move only on unmetered networks: the first value at
    /// once, then one after each change.
    pub fn subscribe_unmetered_only(&self) -> bae_store::live_query::LiveValues<bool> {
        self.library.manager().values_until_closed(self.library.store().subscribe_unmetered_only())
    }

    delegate_lib!(store, is_sync_paused => uploads_paused() -> bool);

    delegate_sync!(manager, watch_activity_bars => watch_activity_bars() -> bae_app_base::ActivityBarsWatch);

    delegate_sync!(transfers, watch_pin_file_transfers => watch_pin_file_transfers() -> bae_transfers::FileTransfersWatch);
}

mod list_reads;
mod picture_tiles;
pub(crate) use picture_tiles::tiled_picture;
#[cfg(desktop)]
pub use picture_tiles::OutsidePicture;
pub use picture_tiles::TiledPicture;
mod history_reads;
mod track_lists;
pub(crate) use track_lists::track_choice;
pub use track_lists::TrackChoice;
#[cfg(test)]
#[path = "app_services_tests.rs"]
mod tests;

mod removal;
