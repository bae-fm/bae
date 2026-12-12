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

// Each delegate macro takes the method's attributes, such as its `cfg`,
// first: rustc keeps no trace of a `cfg` on a macro's call, and the typed
// lints tell test code by the `cfg` on the method.
macro_rules! delegate_sync {
    ($(#[$meta:meta])* $field:ident, $name:ident => $target:ident($($arg:ident: $ty:ty),* $(,)?) -> $ret:ty) => {
        $(#[$meta])*
        pub fn $name(&self, $($arg: $ty),*) -> $ret {
            self.library.$field().$target($($arg),*)
        }
    };
}

/// A live query of one of the library's parts, as a surface pulls its values.
macro_rules! delegate_values_of {
    ($(#[$meta:meta])* $field:ident, $name:ident => $target:ident($($arg:ident: $ty:ty),* $(,)?) -> $value:ty) => {
        $(#[$meta])*
        pub fn $name(&self, $($arg: $ty),*) -> bae_store::live_query::LiveValues<$value> {
            self.library.manager().values_until_closed(self.library.$field().$target($($arg),*))
        }
    };
}

macro_rules! delegate_async {
    ($(#[$meta:meta])* $field:ident, $name:ident => $target:ident($($arg:ident: $ty:ty),* $(,)?) -> $ret:ty) => {
        $(#[$meta])*
        pub async fn $name(&self, $($arg: $ty),*) -> $ret {
            self.library.$field().$target($($arg),*).await
        }
    };
}

/// A read the library's views answer as it is, its failure told as a
/// library error.
macro_rules! delegate_view {
    ($(#[$meta:meta])* $name:ident => $target:ident($($arg:ident: $ty:ty),* $(,)?) -> $ok:ty) => {
        $(#[$meta])*
        pub async fn $name(&self, $($arg: $ty),*) -> Result<$ok, bae_app_base::LibraryError> {
            Ok(self.library.views().$target($($arg),*).await?)
        }
    };
}

/// A call to one of the library's parts, its failure told as a library error.
macro_rules! delegate_lib {
    ($(#[$meta:meta])* $field:ident, $name:ident => $target:ident($($arg:ident: $ty:ty),* $(,)?) -> $ok:ty) => {
        $(#[$meta])*
        pub async fn $name(&self, $($arg: $ty),*) -> Result<$ok, bae_app_base::LibraryError> {
            Ok(self.library.$field().$target($($arg),*).await?)
        }
    };
}

/// A credit name a person entered, refused when blank.
pub fn credit_name(name: &str) -> Result<bae_store::EnteredName, bae_app_base::LibraryError> {
    bae_store::EnteredName::parse(name).map_err(|bae_store::BlankName| {
        bae_app_base::LibraryError::Edit(
            bae_types::edit_validation::EditValidationError::EmptyPersonName,
        )
    })
}

/// The apps' library service: the calls the apps make on the open library.
#[derive(Clone)]
pub struct AppServices {
    library: bae_app_base::OpenLibrary,
}

/// The formats a save panel's menu lists, read live, with the one its pop-up
/// shows chosen: the format the person selected while a row holds it, else
/// the format the last save used. The selection changes in place through
/// [`bae_store::live_query::LiveRead::set`].
pub type LiveSaveChoice =
    bae_store::live_query::LiveRead<String, Vec<crate::types::BridgeSaveChoiceRow>>;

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

    /// Report a bug found in work on these services that has no caller to
    /// fail, such as closing a library whose handle was released, to the log
    /// and the platform's crash reporter.
    pub fn report_bug(&self, operation: &str, error: &dyn std::fmt::Display) {
        self.library.manager().report_bug(operation, error);
    }

    /// Run `task` as the library's own work until it ends, `stop` is
    /// cancelled, or the library closes. Closing or removing the library ends
    /// it with the manager's other tasks, before the store closes, so it never
    /// reads a closed store. A panic in it is reported as a bug. A library
    /// that has closed starts nothing and says so.
    pub fn spawn_library_task(
        &self,
        task_name: &'static str,
        stop: bae_app_base::CancellationToken,
        task: impl std::future::Future<Output = ()> + Send + 'static,
    ) -> Result<(), bae_app_base::LibraryError> {
        self.library.manager().spawn_stoppable_task(task_name, stop, task, |_| {})
    }

    /// The library's preferences as stored now, as the settings screens read
    /// them.
    pub async fn config(&self) -> Result<crate::types::BridgeConfig, bae_store::DbError> {
        let manager = self.library.manager();
        crate::reads::preferences::config(self.library.store(), &manager.library_path()).await
    }

    /// The library's preferences as the settings screens read them: the
    /// first value at once, then one after each write that changes them.
    pub fn subscribe_config(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgeConfig> {
        let manager = self.library.manager();
        manager.values_until_closed(crate::reads::preferences::subscribe_config(
            self.library.store(),
            &manager.library_path(),
        ))
    }

    /// How this device saves as stored now.
    pub async fn saving(&self) -> Result<crate::types::BridgeSaving, bae_store::DbError> {
        crate::reads::saving::saving(self.library.store()).await
    }

    /// How this device saves: the first value at once, then one after each
    /// change.
    pub fn subscribe_saving(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgeSaving> {
        self.library
            .manager()
            .values_until_closed(crate::reads::saving::subscribe_saving(self.library.store()))
    }

    /// The storage the library records for this device and person, as stored
    /// now.
    pub async fn recorded_storage(
        &self,
    ) -> Result<crate::types::BridgeRecordedStorage, bae_store::DbError> {
        crate::reads::recorded_storage::recorded_storage(self.library.store()).await
    }

    /// The recorded storage: the first value at once, then one after each
    /// change.
    pub fn subscribe_recorded_storage(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgeRecordedStorage> {
        self.library.manager().values_until_closed(
            crate::reads::recorded_storage::subscribe_recorded_storage(self.library.store()),
        )
    }

    /// The save formats in menu order, with the one a save panel shows for
    /// the format `selected` chosen: that format while a row holds it, else
    /// the one the last save used. To select another format, set it on the
    /// same read.
    pub fn subscribe_save_choice(&self, selected: String) -> LiveSaveChoice {
        LiveSaveChoice::new(
            self.library.manager().until_closed(crate::reads::saving::subscribe_save_choice(
                self.library.store(),
                selected,
            )),
            |_read, choice| Some(choice),
        )
    }

    /// The save preset `id`, which the format editor reads live: none once no
    /// preset has the id.
    pub fn subscribe_save_preset(
        &self,
        id: String,
    ) -> bae_store::live_query::LiveValues<Option<crate::types::BridgeSavePreset>> {
        self.library.manager().values_until_closed(crate::reads::saving::subscribe_save_preset(
            self.library.store(),
            id,
        ))
    }

    /// The part of the preferences `part` takes: the first value at once,
    /// then one after each write that changes it.
    pub fn follow_preferences<T: Clone + PartialEq + Send + 'static>(
        &self,
        part: impl Fn(bae_preferences::Preferences) -> T + Send + Sync + 'static,
    ) -> bae_store::live_query::LiveValues<T> {
        self.library.manager().follow_preferences(part)
    }

    /// The artist sections of the album grid grouped by artist under `sort`:
    /// every artist's heading and where its albums start, the first value at
    /// once, then a new value after each write that changes the albums or
    /// artists the query reads.
    pub fn subscribe_album_sections(
        &self,
        sort: &[crate::types::BridgeSortCriterion],
    ) -> bae_store::live_query::LiveValues<Vec<crate::types::BridgeLibraryBrowseSection>> {
        self.library.manager().values_until_closed(
            crate::reads::album_grid::subscribe_album_sections(self.library.store(), sort),
        )
    }

    /// Where the album `album_id`'s card is in the grid under `sort`: its
    /// card in the group of the artist `section` when that group holds one,
    /// else its first card. The first value comes at once, then one after
    /// each write that moves the card.
    pub fn subscribe_album_place(
        &self,
        sort: &[crate::types::BridgeSortCriterion],
        album_id: &str,
        group_by_artist: bool,
        section: Option<&str>,
    ) -> bae_store::live_query::LiveValues<Option<crate::types::BridgeAlbumPlace>> {
        self.library.manager().values_until_closed(crate::reads::album_grid::subscribe_album_place(
            self.library.store(),
            sort,
            album_id,
            group_by_artist,
            section,
        ))
    }

    /// Which of the albums the grid has selected are gone from the library,
    /// as one live query whose ids move in place as the selection changes; it
    /// starts with none.
    pub fn subscribe_album_selection(&self) -> crate::live_reads::LiveAlbumSelection {
        let manager = self.library.manager();
        crate::live_reads::LiveAlbumSelection::new(
            manager.until_closed(crate::reads::album_grid::subscribe_album_selection(
                self.library.store(),
                std::collections::BTreeSet::new(),
            )),
            |read, gone| {
                Some(crate::live_reads::AlbumSelectionSnapshot {
                    requested: read.request.clone(),
                    gone,
                })
            },
        )
    }

    /// One live library search, pointed at a new query in place as the
    /// person types; it starts with no query.
    pub fn subscribe_library_search(&self) -> bae_views::LiveLibrarySearch {
        let query = self.library.manager().until_closed(
            self.library.views().subscribe_library_search(None, bae_views::SEARCH_RESULT_LIMIT),
        );
        bae_views::LiveLibrarySearch::new(query, |read, projection| {
            Some(bae_views::LibrarySearchSnapshot {
                query: read.request.clone(),
                results: bae_views::resolve_library_search_projection(projection),
                request_revision: read.revision,
            })
        })
    }

    pub fn subscribe_playback_progress(&self) -> bae_playback::PlaybackProgressFeed {
        self.library.playback().subscribe_progress()
    }

    delegate_async!(manager, preferences => preferences() -> Result<bae_preferences::Preferences, bae_store::DbError>);
    delegate_sync!(manager, library_path => library_path() -> std::path::PathBuf);
    delegate_sync!(store, store_id => store_id() -> coven::StoreId);
    delegate_async!(secrets, ensure_mcp_token => ensure_mcp_token() -> Result<String, bae_preferences::SecretError>);
    delegate_async!(secrets, set_mcp_token => set_mcp_token(token: String) -> Result<(), bae_preferences::SecretError>);
    delegate_async!(preferences, set_cast_enabled => set_cast_enabled(enabled: bool) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(preferences, set_cast_transcode_format => set_cast_transcode_format(format: bae_preferences::CastTranscodeFormat) -> Result<(), bae_preferences::PreferencesError>);
    pub fn store_key_state(&self) -> Result<coven::StoreKeyState, bae_app_base::LibraryError> {
        Ok(self.library.store().store_key_state()?)
    }
    delegate_async!(preferences, set_max_concurrent_uploads => set_max_concurrent_uploads(n: u32) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(preferences, set_max_concurrent_downloads => set_max_concurrent_downloads(n: u32) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(preferences, set_side_pause_countdown => set_side_pause_countdown(countdown: bae_preferences::SidePauseCountdown) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(preferences, set_show_remaining_time => set_show_remaining_time(enabled: bool) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(preferences, set_library_full_width => set_library_full_width(enabled: bool) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(preferences, set_album_head_detail => set_album_head_detail(detail: bae_preferences::AlbumHeadDetail) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(preferences, set_ask_before_unpinning => set_ask_before_unpinning(enabled: bool) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(preferences, set_identify_automatically => set_identify_automatically(enabled: bool) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(preferences, set_import_when_identified => set_import_when_identified(enabled: bool) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(preferences, set_import_destination => set_import_destination(destination: bae_preferences::ImportDestination) -> Result<(), bae_preferences::PreferencesError>);

    /// Ask, or stop asking, one metadata source — the switch on the Find online
    /// header and in Settings, which are two views of this one preference.
    ///
    /// Written here rather than delegated, because switching a source off is
    /// not only a preference: everything already asking it has to stop, which
    /// import does once the preference is written.
    pub async fn set_metadata_source_enabled(
        &self,
        source: bae_catalogs::catalog::LookupCatalog,
        enabled: bool,
    ) -> Result<(), MetadataSourceSwitchError> {
        self.library.preferences().set_metadata_source_enabled(source, enabled).await?;
        #[cfg(desktop)]
        if !enabled {
            bae_import::stop_asking_metadata_source(
                self.library.import(),
                self.library.identification(),
                source,
            )
            .await
            .map_err(bae_app_base::LibraryError::from)?;
        }
        Ok(())
    }

    delegate_async!(preferences, add_save_preset => add_save_preset(preset: bae_preferences::SavePreset) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(preferences, replace_save_preset => replace_save_preset(preset: bae_preferences::SavePreset) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(preferences, delete_save_preset => delete_save_preset(id: String) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(preferences, set_save_embed_cover => set_save_embed_cover(on: bool) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(preferences, set_save_cover_file => set_save_cover_file(on: bool) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(preferences, set_save_loudness_tags => set_save_loudness_tags(on: bool) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(preferences, set_save_folder_pattern => set_save_folder_pattern(pattern: bae_preferences::SaveFolderPattern) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(preferences, set_save_filename_pattern => set_save_filename_pattern(pattern: bae_preferences::SaveFilenamePattern) -> Result<(), bae_preferences::PreferencesError>);
    pub async fn rename_library(
        &self,
        name: &bae_store::EnteredName,
    ) -> Result<(), bae_app_base::LibraryError> {
        Ok(self.library.membership().rename_store(name.as_str()).await?)
    }
    pub async fn unlock_store_key(&self) -> Result<(), bae_app_base::LibraryError> {
        self.library.store().unlock_store_key().await?;
        Ok(())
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
    delegate_async!(transfers, set_downloads_paused => set_downloads_paused(paused: bool) -> Result<(), bae_transfers::TransferError>);
    delegate_async!(transfers, cancel_download => cancel_download(release_id: &str) -> Result<(), bae_transfers::TransferError>);
    delegate_async!(transfers, retry_download => retry_download(release_id: &str) -> Result<(), bae_transfers::TransferError>);
    delegate_async!(transfers, retry_downloads => retry_downloads() -> Result<(), bae_transfers::TransferError>);
    /// Order this device's names in the language `tag` (a language tag, such
    /// as the app's preferred language), as `Records::set_sort_language`
    /// does.
    pub async fn set_sort_language(&self, tag: &str) -> Result<(), bae_records::SortLanguageError> {
        self.library.records().set_sort_language(tag).await
    }

    delegate_lib!(records, edit_person => edit_person(person_id: &str, edit: bae_records::PersonEdit) -> ());
    delegate_lib!(records, set_main_person_picture => set_main_person_picture(person_id: &str, picture_id: &str) -> ());
    delegate_lib!(records, remove_person_picture => remove_person_picture(person_id: &str, picture_id: &str) -> ());
    delegate_lib!(records, merge_people => merge_people(person_id: &str, other_id: &str, kept: bae_records::KeptName) -> ());

    /// Keep a picture for the artist `person_id`: the image in `bytes`, in any
    /// format bae reads, downscaled to the JPEG bae stores. `origin_url` is
    /// the address of the source picture a Keep copied, `None` for a picked
    /// file. Returns the picture's id.
    pub async fn keep_person_picture(
        &self,
        person_id: &str,
        bytes: Vec<u8>,
        origin_url: Option<String>,
    ) -> Result<String, bae_app_base::LibraryError> {
        Ok(self
            .library
            .records()
            .keep_person_image(self.library.diagnostics(), person_id, bytes, origin_url)
            .await?)
    }
    /// The albums of the grid's cards from the card `from` to the card `to`,
    /// both included, each album once, in the grid's order under `sort` and
    /// `group_by_artist`.
    pub async fn album_ids_between(
        &self,
        sort: &[crate::types::BridgeSortCriterion],
        group_by_artist: bool,
        from: crate::reads::album_grid::AlbumCard<'_>,
        to: crate::reads::album_grid::AlbumCard<'_>,
    ) -> Result<Vec<String>, bae_store::DbError> {
        crate::reads::album_grid::album_ids_between(
            self.library.store(),
            sort,
            group_by_artist,
            from,
            to,
        )
        .await
    }
    /// The albums of `album_ids` the grid lists, each once, in the grid's
    /// order under `sort` and `group_by_artist`.
    pub async fn albums_in_browse_order(
        &self,
        sort: &[crate::types::BridgeSortCriterion],
        album_ids: Vec<String>,
        group_by_artist: bool,
    ) -> Result<Vec<crate::types::BridgeAlbum>, bae_store::DbError> {
        crate::reads::album_grid::albums_in_browse_order(
            self.library.store(),
            sort,
            album_ids,
            group_by_artist,
        )
        .await
    }
    delegate_view!(find_release_track_list => find_release_track_list(release_id: &str) -> Option<bae_views::album_detail::AlbumTrackList>);
    /// The album `album_id` as a media browser's item shows it; `None` when
    /// the album grid doesn't list it.
    pub async fn find_album_item(
        &self,
        album_id: &str,
    ) -> Result<Option<crate::types::BridgeAlbum>, bae_store::DbError> {
        crate::reads::album_grid::find_album_item(self.library.store(), album_id).await
    }
    /// The composer `person_id` as a media browser's item shows it; `None`
    /// when the composer list doesn't show it.
    pub async fn find_composer_item(
        &self,
        person_id: &str,
    ) -> Result<Option<crate::types::BridgeComposerSummary>, bae_store::DbError> {
        crate::reads::composer_list::find_composer_item(self.library.store(), person_id).await
    }
    /// The work `work_id` as a media browser's item shows it, read once;
    /// `None` for a work the library does not hold.
    pub async fn find_work_item(
        &self,
        work_id: &str,
    ) -> Result<Option<crate::types::BridgeWorkSummary>, bae_app_base::LibraryError> {
        Ok(crate::reads::work_rows::find_work_item(self.library.store(), work_id).await?)
    }
    delegate_view!(find_release_detail => find_release_detail(release_id: &str) -> Option<bae_views::album_detail::ReleaseDetail>);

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
    delegate_async!(#[cfg(desktop)] manager, read_release_document => read_release_document(release_id: &str, file_id: &str) -> Result<String, bae_app_base::LibraryError>);

    /// Resolve a mix of album and track IDs into track IDs. An album expands to the
    /// tracks of its primary release, its lowest-ordered one.
    pub async fn resolve_to_track_ids(
        &self,
        ids: &[String],
    ) -> Result<Vec<String>, bae_app_base::LibraryError> {
        self.library.records().track_ids_of_albums_and_tracks(ids).await?.map_err(
            |bae_records::UnknownTrackSource(id)| {
                bae_app_base::LibraryError::TrackMapping(format!(
                    "ID not found as album or track: {id}"
                ))
            },
        )
    }
    delegate_async!(#[cfg(desktop)] manager, change_cover => change_cover(release_id: &str, selection: bae_app_base::CoverSelection) -> Result<(), bae_app_base::LibraryError>);
    delegate_lib!(records, set_album_primary_release => set_album_primary_release(album_id: &str, primary_release_id: &str) -> ());
    delegate_async!(transfers, unpin_releases => unpin_releases(release_ids: &[String]) -> Result<(), bae_transfers::TransferError>);
    delegate_async!(manager, clear_cache => clear_cache() -> Result<(), bae_app_base::LibraryError>);
    delegate_async!(manager, set_cache_limit => set_cache_limit(limit: bae_records::CacheLimit) -> Result<(), bae_app_base::LibraryError>);
    delegate_async!(manager, delete_data_from_before_reset => delete_data_from_before_reset() -> Result<(), bae_app_base::LibraryError>);
    delegate_values_of!(manager, subscribe_device_storage => subscribe_device_storage() -> bae_app_base::DeviceStorage);
    delegate_async!(transfers, upload_releases => upload_releases(release_ids: &[String]) -> Result<bae_transfers::UploadReleasesOutcome, bae_transfers::TransferError>);
    delegate_async!(#[cfg(desktop)] transfers, move_releases_to_this_device => move_releases_to_this_device(release_ids: Vec<String>, folder: &std::path::Path) -> Result<(), bae_transfers::TransferError>);
    delegate_lib!(records, delete_release => delete_requested_release(release_id: &str) -> ());
    delegate_lib!(records, delete_album => delete_requested_album(album_id: &str) -> ());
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
    delegate_lib!(membership, generate_restore_code => generate_restore_code() -> bae_members::membership::RestoreCodeShare);
    delegate_lib!(membership, remove_member => remove_member(member: &coven::MemberId) -> ());
    pub fn subscribe_members(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgeMembership> {
        let query = crate::reads::members::subscribe_members(self.library.store());
        self.library.manager().values_until_closed(query)
    }
    delegate_async!(membership, this_device_name => this_device_name() -> Result<String, bae_store::DbError>);
    delegate_sync!(membership, hold_invite_screen_sync => hold_invite_screen_sync() -> coven::SyncOftenGuard);
    delegate_lib!(membership, add_device => add_device() -> bae_members::membership::AddingDevice);
    delegate_values_of!(membership, follow_add_device => follow_add_device(pairing: coven::AddDeviceId) -> Option<coven::AddDeviceStatus>);
    delegate_lib!(membership, approve_add_device => approve_add_device(request: &coven::AddDeviceRequest) -> ());
    delegate_lib!(membership, decline_add_device => decline_add_device(request: &coven::AddDeviceRequest) -> ());
    delegate_lib!(membership, end_add_device => end_add_device(pairing: coven::AddDeviceId) -> ());
    delegate_lib!(membership, remove_device => remove_device_offering_cut_off(device: coven::DeviceId) -> bae_members::membership::DeviceRemoval);
    delegate_lib!(membership, confirm_device_cut_off => confirm_device_cut_off(device: coven::DeviceId) -> bae_members::membership::DeviceCutOff);
    delegate_lib!(membership, set_member_role => set_member_role(member: &coven::MemberId, role: coven::MemberRole) -> ());
    pub(crate) fn subscribe_admin_changes(
        &self,
        request: crate::reads::admin_changes::AdminChangesRequest,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgeAdminChanges> {
        let query = request.subscribe(self.library.store());
        self.library.manager().values_until_closed(query)
    }
    delegate_lib!(membership, acknowledge_admin_change => acknowledge_admin_change(operation: coven::OperationId) -> ());
    delegate_lib!(membership, invite_member => invite_member(role: coven::MemberRole, access: coven::InviteAccess, lifetime: coven::InviteLifetime) -> coven::InviteId);
    /// This device's open invites, each with the pending record of its
    /// operation when coven holds one.
    pub fn subscribe_invites(
        &self,
    ) -> bae_store::live_query::LiveValues<Vec<crate::types::BridgeInviteEntry>> {
        let query = crate::reads::invites::subscribe_invites(self.library.store());
        self.library.manager().values_until_closed(query)
    }

    /// The open invite `invite`, live: none once it has ended.
    pub fn subscribe_invite(
        &self,
        invite: coven::InviteId,
    ) -> bae_store::live_query::LiveValues<Option<crate::types::BridgeInvite>> {
        let query = crate::reads::invites::subscribe_invite(self.library.store(), invite);
        self.library.manager().values_until_closed(query)
    }

    /// The first of this device's open invites whose join request waits for
    /// the admin's decision, other than those in `closed`, live.
    pub fn subscribe_waiting_join_request(
        &self,
        closed: Vec<coven::InviteId>,
    ) -> bae_store::live_query::LiveValues<Option<crate::types::BridgeInvite>> {
        let query = crate::reads::invites::subscribe_waiting_request(self.library.store(), closed);
        self.library.manager().values_until_closed(query)
    }
    delegate_lib!(membership, dismiss_refused_invite => dismiss_refused_invite(operation: coven::OperationId) -> ());
    delegate_lib!(membership, approve_join_request => approve_join_request(request: &coven::JoinRequest) -> ());
    delegate_lib!(store, decline_join_request => decline_join_request(request: &coven::JoinRequest) -> ());

    /// Cancel an invite and take back its access. Once approval of its
    /// person has begun, the invite can't be cancelled (§5.6).
    pub async fn cancel_invite(
        &self,
        invite: &coven::InviteId,
    ) -> Result<(), bae_app_base::LibraryError> {
        match self.library.membership().cancel_invite(invite).await {
            Err(error @ coven::SyncError::InvitationChanged) => {
                Err(bae_app_base::LibraryError::InviteJoining(error))
            }
            result => Ok(result?),
        }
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
    /// The album the release `release_id` is a release of.
    pub async fn get_album_id_for_release(
        &self,
        release_id: &str,
    ) -> Result<String, bae_app_base::LibraryError> {
        self.library.records().find_album_id_for_release(release_id).await?.ok_or_else(|| {
            bae_app_base::LibraryError::ReleaseMissing { release_id: release_id.to_string() }
        })
    }
    delegate_async!(#[cfg(desktop)] release_editor, open_release_edit => open_release_edit(release_id: &str) -> Result<bae_import::ReleaseEditForm, bae_import::ReleaseEditError>);
    delegate_async!(#[cfg(desktop)] release_editor, apply_release_edit_catalog => apply_release_edit_catalog(form: bae_import::ReleaseEditForm, link: &bae_identify::PressingLink, steps: &bae_import::CatalogApplySteps) -> Result<bae_import::ReleaseEditForm, bae_import::ReleaseEditError>);
    delegate_async!(#[cfg(desktop)] release_editor, clear_release_edit => clear_release_edit(form: bae_import::ReleaseEditForm) -> Result<bae_import::ReleaseEditForm, bae_import::ReleaseEditError>);
    delegate_async!(#[cfg(desktop)] release_editor, save_release_edit => save_release_edit(form: bae_import::ReleaseEditForm, gone: bae_import::GonePick, lost: bae_import::LostTrackData) -> Result<bae_import::ReleaseEditForm, bae_import::ReleaseEditError>);

    /// `form` with what the release's audio files and CUE sheets on this
    /// device say about it in place of its values, read as the import reads
    /// a folder's tags; the records, the sides picked for CUE sheets and the
    /// album pick stay as they are, and nothing is written until a save.
    #[cfg(desktop)]
    pub async fn apply_release_edit_file_tags(
        &self,
        form: bae_import::ReleaseEditForm,
    ) -> Result<bae_import::ReleaseEditForm, bae_import::ImportError> {
        let values = self.library.import().release_file_tag_values(&form).await?;
        Ok(form.applying_values(values))
    }

    delegate_async!(#[cfg(desktop)] transfers, enqueue_export => enqueue_export(release_id: &str, target_dir: std::path::PathBuf) -> Result<(), bae_transfers::TransferError>);
    delegate_async!(#[cfg(desktop)] transfers, enqueue_release_save => enqueue_release_save(release_id: &str, target_dir: std::path::PathBuf, preset_id: &str) -> Result<(), bae_transfers::TransferError>);
    delegate_async!(#[cfg(desktop)] transfers, save_track => save_track(track_id: &str, output_path: &std::path::Path, preset_id: &str) -> Result<(), bae_transfers::TransferError>);
    delegate_async!(#[cfg(desktop)] transfers, save_track_suggested_name => save_track_suggested_name(track_id: &str) -> Result<String, bae_transfers::TransferError>);
    delegate_async!(#[cfg(desktop)] release_editor, apply_release_metadata_user_edit => apply_release_metadata_user_edit(release_id: &str, edit: &bae_import::ReleaseMetadataEdit) -> Result<(), bae_import::ReleaseEditError>);
    delegate_async!(#[cfg(desktop)] release_editor, change_release_pressing_fact => change_release_pressing_fact(release_id: &str, edit: bae_import::PressingFactEdit) -> Result<(), bae_import::ReleaseEditError>);
    delegate_view!(find_release_track => find_release_track(release_id: &str, track_id: &str) -> Option<bae_views::album_detail::ListedTrack>);
    delegate_view!(search_library => search_library(query: &bae_views::LibrarySearchQuery) -> bae_views::album_detail::SearchResults);
    delegate_view!(search_top_playable => search_top_playable(query: &bae_views::LibrarySearchQuery) -> Option<bae_views::DbTopPlayable>);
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

    delegate_lib!(store, library_name => store_name() -> String);
    pub fn subscribe_library_name(&self) -> bae_store::live_query::LiveValues<String> {
        self.library.manager().values_until_closed(self.library.store().subscribe_store_name())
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

    /// Set how playback evens out loudness on this device. The setting is
    /// written first, then playback applies it at once to the track playing
    /// and the one staged after it.
    pub async fn set_replay_gain_mode(
        &self,
        mode: bae_preferences::ReplayGainMode,
    ) -> Result<(), bae_preferences::PreferencesError> {
        self.library.preferences().set_replay_gain_mode(mode).await?;
        self.library.playback().set_replay_gain_mode(mode);
        Ok(())
    }

    /// Set whether playback pauses between vinyl/cassette sides and CD discs. Turning it on
    /// must take effect at the boundary already staged for gapless playback,
    /// not just the next one: `preload_next_track` decides staging once, at
    /// preload time, so writing the config alone leaves an already-staged
    /// track to cross gaplessly. Turning it off needs no follow-up — the
    /// drain-time gate (`side_pause_for_queue_front`) already re-reads the
    /// config before every boundary.
    pub async fn set_pause_between_sides(
        &self,
        enabled: bool,
    ) -> Result<(), bae_preferences::PreferencesError> {
        self.library.preferences().set_pause_between_sides(enabled).await?;
        if enabled {
            self.library.playback().reevaluate_side_pause_staging();
        }
        Ok(())
    }
}

mod detail_reads;
#[cfg(desktop)]
mod import;
#[cfg(desktop)]
mod import_list_reads;
mod list_reads;
#[cfg(desktop)]
mod pane;
mod person_catalogs;
pub use person_catalogs::{
    CatalogSearchWatch, PersonCatalogError, PersonSourceMenusWatch, PersonSourcePicturesWatch,
};
mod answer_watch;
pub use answer_watch::{AnswerWatch, AnswerWatchError};
mod catalog_people;
pub use catalog_people::CatalogPeopleWatch;
mod person_source_menus;
pub use person_source_menus::{
    FieldMenu, MenuRow, MenuState, PictureSection, PicturesState, SourceMenus, SourcePicture,
    SourcePictureSections,
};
mod picture_tiles;
#[cfg(desktop)]
pub use picture_tiles::OutsidePicture;
pub use picture_tiles::TiledPicture;
mod playback_reads;
mod track_lists;
pub use track_lists::{PickList, PickedTracksError};
mod queue_reads;
#[cfg(desktop)]
mod release_edit_reads;
#[cfg(desktop)]
mod release_files_reads;
mod release_gallery_reads;
mod release_queue_reads;
#[cfg(desktop)]
mod selection;
#[cfg(desktop)]
mod storage_inspector_reads;
mod storage_reads;
#[cfg(test)]
#[path = "app_services_tests.rs"]
mod tests;

mod personal;
pub use personal::PlayPlaylistError;

mod removal;
