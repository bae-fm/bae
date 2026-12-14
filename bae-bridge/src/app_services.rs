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

    pub fn subscribe_playback_progress(&self) -> bae_playback::PlaybackProgressFeed {
        self.library.playback().subscribe_progress()
    }

    delegate_async!(manager, preferences => preferences() -> Result<bae_preferences::Preferences, bae_store::DbError>);

    delegate_sync!(manager, library_path => library_path() -> std::path::PathBuf);

    delegate_sync!(store, store_id => store_id() -> coven::StoreId);

    delegate_async!(preferences, set_cast_enabled => set_cast_enabled(enabled: bool) -> Result<(), bae_preferences::PreferencesError>);

    delegate_async!(preferences, set_cast_transcode_format => set_cast_transcode_format(format: bae_preferences::CastTranscodeFormat) -> Result<(), bae_preferences::PreferencesError>);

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

    delegate_async!(transfers, set_downloads_paused => set_downloads_paused(paused: bool) -> Result<(), bae_transfers::TransferError>);

    delegate_async!(transfers, cancel_download => cancel_download(release_id: &str) -> Result<(), bae_transfers::TransferError>);

    delegate_async!(transfers, retry_download => retry_download(release_id: &str) -> Result<(), bae_transfers::TransferError>);

    delegate_async!(transfers, retry_downloads => retry_downloads() -> Result<(), bae_transfers::TransferError>);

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

    delegate_async!(transfers, unpin_releases => unpin_releases(release_ids: &[String]) -> Result<(), bae_transfers::TransferError>);

    delegate_async!(transfers, upload_releases => upload_releases(release_ids: &[String]) -> Result<bae_transfers::UploadReleasesOutcome, bae_transfers::TransferError>);

    delegate_async!(#[cfg(desktop)] transfers, move_releases_to_this_device => move_releases_to_this_device(release_ids: Vec<String>, folder: &std::path::Path) -> Result<(), bae_transfers::TransferError>);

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

    delegate_async!(transfers, enqueue_pins => enqueue_pins(release_ids: Vec<String>) -> Result<(), bae_transfers::TransferError>);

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
    delegate_async!(#[cfg(desktop)] transfers, enqueue_export => enqueue_export(release_id: &str, target_dir: std::path::PathBuf) -> Result<(), bae_transfers::TransferError>);

    delegate_async!(#[cfg(desktop)] transfers, enqueue_release_save => enqueue_release_save(release_id: &str, target_dir: std::path::PathBuf, preset_id: &str) -> Result<(), bae_transfers::TransferError>);

    delegate_async!(#[cfg(desktop)] transfers, save_track => save_track(track_id: &str, output_path: &std::path::Path, preset_id: &str) -> Result<(), bae_transfers::TransferError>);

    delegate_async!(#[cfg(desktop)] transfers, save_track_suggested_name => save_track_suggested_name(track_id: &str) -> Result<String, bae_transfers::TransferError>);

    delegate_async!(#[cfg(desktop)] release_editor, apply_release_metadata_user_edit => apply_release_metadata_user_edit(release_id: &str, edit: &bae_import::ReleaseMetadataEdit) -> Result<(), bae_import::ReleaseEditError>);

    delegate_async!(#[cfg(desktop)] release_editor, change_release_pressing_fact => change_release_pressing_fact(release_id: &str, edit: bae_import::PressingFactEdit) -> Result<(), bae_import::ReleaseEditError>);

    delegate_async!(#[cfg(desktop)] transfers, set_outputs_paused => set_outputs_paused(paused: bool) -> Result<(), bae_transfers::TransferError>);

    delegate_async!(#[cfg(desktop)] transfers, cancel_output => cancel_output(release_id: &str) -> Result<(), bae_transfers::TransferError>);

    delegate_async!(playback, playback_play_release => play_release(release_id: String, start_track_id: Option<String>, shuffle: bool) -> Result<bae_playback::PlayOutcome, bae_playback::PlayError>);

    delegate_async!(playback, playback_play_releases => play_releases(release_ids: Vec<String>) -> Result<bae_playback::PlayOutcome, bae_playback::PlayError>);

    delegate_async!(playback, playback_play_tracks => play_tracks(tracks: bae_records::TrackList, start: bae_playback::tables::TracksStart) -> Result<bae_playback::PlayOutcome, bae_playback::PlayError>);

    delegate_async!(playback, playback_play_library_shuffled => play_library_shuffled() -> Result<bae_playback::PlayOutcome, bae_playback::PlayError>);

    delegate_sync!(playback, playback_pause => pause() -> ());

    delegate_sync!(playback, playback_resume => resume() -> ());

    delegate_sync!(playback, playback_cancel_side_pause_countdown => cancel_side_pause_countdown() -> ());

    delegate_sync!(playback, playback_stop => stop() -> ());

    delegate_sync!(playback, playback_next => next() -> ());

    delegate_sync!(playback, playback_previous => previous() -> ());

    delegate_sync!(playback, playback_seek_by_ratio => seek_by_ratio(ratio: f64) -> ());

    delegate_sync!(playback, playback_set_volume_live => set_volume_live(volume: f32) -> ());

    delegate_sync!(playback, playback_set_muted => set_muted(muted: bool) -> ());

    delegate_sync!(playback, playback_set_local_zone => set_local_zone(zone: bae_playback::LocalZoneRef) -> ());

    delegate_sync!(playback, playback_play_on => play_on(link: bae_playback::renderer::RendererLink, device: bae_playback::renderer::CastReceiver, media_source: bae_playback::renderer::RendererMediaSource) -> ());

    delegate_sync!(playback, playback_play_on_airplay => play_on_airplay(sink: Box<dyn bae_playback::airplay_output::AirPlaySink>, device: bae_playback::renderer::CastReceiver) -> ());

    delegate_sync!(playback, playback_stop_remote => stop_remote() -> ());

    delegate_sync!(playback, playback_preview_play => preview_play(target: bae_track_audio::PreviewTarget) -> ());

    delegate_sync!(playback, playback_preview_stop => preview_stop() -> ());

    delegate_sync!(playback, playback_preview_toggle_pause => preview_toggle_pause() -> ());

    delegate_sync!(playback, playback_preview_set_paused => preview_set_paused(paused: bool) -> ());

    delegate_sync!(playback, playback_preview_seek_by_ratio => preview_seek_by_ratio(ratio: f64) -> ());

    /// Set the volume, sent at this call; the future answers once playback has stored it, or why it has not.
    pub fn playback_set_volume(
        &self,
        volume: f32,
    ) -> impl std::future::Future<Output = Result<(), bae_playback::SetVolumeError>> + Send + 'static
    {
        self.library.playback().set_volume(volume)
    }

    /// Set how the queue repeats, sent at this call; the future answers once it is set or why it is not.
    pub fn playback_set_repeat_mode(
        &self,
        mode: bae_playback::RepeatMode,
    ) -> impl std::future::Future<Output = Result<(), bae_playback::QueueEditError>> + Send + 'static
    {
        self.library.playback().set_repeat_mode(mode)
    }

    /// Shuffle the context lane or put it back in order, sent at this call; the future answers once it is done or why it is not.
    pub fn playback_set_shuffle(
        &self,
        on: bool,
    ) -> impl std::future::Future<Output = Result<(), bae_playback::QueueEditError>> + Send + 'static
    {
        self.library.playback().set_shuffle(on)
    }

    /// Add tracks to the end of Up Next. This call sends the command at once;
    /// the future returns the number of tracks added, or the error that stopped
    /// them all.
    pub fn playback_add_to_queue(
        &self,
        tracks: bae_records::TrackList,
    ) -> impl std::future::Future<Output = Result<usize, bae_playback::QueueEditError>> + Send + 'static
    {
        self.library.playback().add_to_queue(tracks)
    }

    /// Add tracks to the front of Up Next. This call sends the command at once;
    /// the future returns the number of tracks added, or the error that stopped
    /// them all.
    pub fn playback_add_next(
        &self,
        tracks: bae_records::TrackList,
    ) -> impl std::future::Future<Output = Result<usize, bae_playback::QueueEditError>> + Send + 'static
    {
        self.library.playback().add_next(tracks)
    }

    /// Add a release's tracks to the end of Up Next. This call sends the
    /// command at once; the future returns the number of tracks added, or the
    /// error that stopped them all.
    pub fn playback_add_release_to_queue(
        &self,
        release_id: String,
    ) -> impl std::future::Future<Output = Result<usize, bae_playback::QueueEditError>> + Send + 'static
    {
        self.library.playback().add_release_to_queue(release_id)
    }

    /// Add a release's tracks to the front of Up Next. This call sends the
    /// command at once; the future returns the number of tracks added, or the
    /// error that stopped them all.
    pub fn playback_add_release_next(
        &self,
        release_id: String,
    ) -> impl std::future::Future<Output = Result<usize, bae_playback::QueueEditError>> + Send + 'static
    {
        self.library.playback().add_release_next(release_id)
    }

    /// Insert tracks into Up Next before the entry at `index`. This call sends
    /// the command at once; the future returns the number of tracks added, or
    /// the error that stopped them all.
    pub fn playback_insert_in_queue(
        &self,
        track_ids: Vec<String>,
        index: usize,
    ) -> impl std::future::Future<Output = Result<usize, bae_playback::QueueEditError>> + Send + 'static
    {
        self.library.playback().insert_in_queue(track_ids, index)
    }

    /// Remove a queue entry, sent at this call, in order with the playback
    /// commands sent before and after it; an entry no longer queued is
    /// already gone, and the future answers `Ok`.
    pub fn playback_remove_entry(
        &self,
        entry_id: bae_playback::QueueEntryId,
    ) -> impl std::future::Future<Output = Result<(), bae_playback::QueueEditError>> + Send + 'static
    {
        self.library.playback().remove_entry(entry_id)
    }

    /// Empty Up Next, sent at this call; the future answers once it is empty
    /// or why it isn't.
    pub fn playback_clear_up_next(
        &self,
    ) -> impl std::future::Future<Output = Result<(), bae_playback::QueueEditError>> + Send + 'static
    {
        self.library.playback().clear_up_next()
    }

    /// Move a queue entry, sent at this call, in order with the playback
    /// commands sent before and after it; the future answers whether it
    /// moved, `false` when the entry is no longer queued in `lane`, or why
    /// the move failed.
    pub fn playback_reorder_entry(
        &self,
        entry_id: bae_playback::QueueEntryId,
        lane: bae_playback::QueueLane,
        position: u64,
    ) -> impl std::future::Future<Output = Result<bool, bae_playback::QueueEditError>> + Send + 'static
    {
        self.library.playback().reorder_entry(entry_id, lane, position)
    }

    /// Drop the context lane, sent at this call; the future answers once it
    /// is dropped or why it isn't.
    pub fn playback_clear_playing_from(
        &self,
    ) -> impl std::future::Future<Output = Result<(), bae_playback::QueueEditError>> + Send + 'static
    {
        self.library.playback().clear_playing_from()
    }

    /// Skip to a queue entry, sent at this call; the future answers once its
    /// track is loading; an entry no longer queued is skipped to by no one, and
    /// the future answers `Ok`.
    pub fn playback_skip_to_entry(
        &self,
        entry_id: bae_playback::QueueEntryId,
    ) -> impl std::future::Future<Output = Result<(), bae_playback::QueueEditError>> + Send + 'static
    {
        self.library.playback().skip_to_entry(entry_id)
    }

    delegate_async!(playback, playback_save_state => save_state() -> ());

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

    delegate_sync!(transfers, watch_outbox_transfers => watch_outbox_transfers() -> bae_transfers::OutboxTransfersWatch);

    delegate_sync!(manager, watch_activity_bars => watch_activity_bars() -> bae_app_base::ActivityBarsWatch);

    delegate_sync!(transfers, watch_upload_file_transfers => watch_upload_file_transfers() -> bae_transfers::FileTransfersWatch);

    delegate_sync!(transfers, watch_pin_file_transfers => watch_pin_file_transfers() -> bae_transfers::FileTransfersWatch);
}

#[cfg(desktop)]
mod import;
#[cfg(desktop)]
mod import_list_reads;
mod list_reads;
#[cfg(desktop)]
mod pane;
mod picture_tiles;
pub(crate) use picture_tiles::tiled_picture;
#[cfg(desktop)]
pub use picture_tiles::OutsidePicture;
pub use picture_tiles::TiledPicture;
mod history_reads;
mod playback_reads;
mod track_lists;
pub(crate) use track_lists::track_choice;
pub use track_lists::TrackChoice;
mod queue_reads;
mod release_queue_reads;
#[cfg(desktop)]
mod selection;
#[cfg(desktop)]
mod storage_inspector_reads;
mod storage_reads;
#[cfg(test)]
#[path = "app_services_tests.rs"]
mod tests;

mod removal;
