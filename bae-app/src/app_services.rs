#[cfg(desktop)]
use bae_import::IdentificationHandle;
#[cfg(desktop)]
use bae_import::ImportServiceHandle;
use bae_library::LibraryManager;
use bae_playback::PlaybackHandle;
use std::sync::Arc;

/// Why switching a metadata source on or off failed: the preference was
/// refused or could not be written, or the searches asking the source could
/// not be closed after it was.
#[derive(Debug, thiserror::Error)]
pub enum MetadataSourceSwitchError {
    #[error(transparent)]
    Preference(#[from] bae_preferences::PreferencesError),
    #[error(transparent)]
    Searches(#[from] bae_library::LibraryError),
}

// Each delegate macro takes the method's attributes, such as its `cfg`,
// first: rustc keeps no trace of a `cfg` on a macro's call, and the typed
// lints tell test code by the `cfg` on the method.
macro_rules! delegate_sync {
    ($(#[$meta:meta])* $field:ident, $name:ident => $target:ident($($arg:ident: $ty:ty),* $(,)?) -> $ret:ty) => {
        $(#[$meta])*
        pub fn $name(&self, $($arg: $ty),*) -> $ret {
            self.inner.$field.$target($($arg),*)
        }
    };
}

/// A live query of the manager's, as a surface pulls its values: the first
/// at once, then one after each write that changes it, until the surface
/// cancels or the library closes.
macro_rules! delegate_values {
    ($(#[$meta:meta])* $name:ident => $target:ident($($arg:ident: $ty:ty),* $(,)?) -> $value:ty) => {
        $(#[$meta])*
        pub fn $name(&self, $($arg: $ty),*) -> bae_store::live_query::LiveValues<$value> {
            let manager = &self.inner.manager;
            manager.values_until_closed(manager.$target($($arg),*))
        }
    };
}

macro_rules! delegate_async {
    ($(#[$meta:meta])* $field:ident, $name:ident => $target:ident($($arg:ident: $ty:ty),* $(,)?) -> $ret:ty) => {
        $(#[$meta])*
        pub async fn $name(&self, $($arg: $ty),*) -> $ret {
            self.inner.$field.$target($($arg),*).await
        }
    };
}

/// A read the library's views answer as it is, its failure told as a
/// library error.
macro_rules! delegate_view {
    ($(#[$meta:meta])* $name:ident => $target:ident($($arg:ident: $ty:ty),* $(,)?) -> $ok:ty) => {
        $(#[$meta])*
        pub async fn $name(&self, $($arg: $ty),*) -> Result<$ok, bae_library::LibraryError> {
            Ok(self.inner.views.$target($($arg),*).await?)
        }
    };
}

/// A call to one of the library's parts, its failure told as a library error.
macro_rules! delegate_lib {
    ($(#[$meta:meta])* $field:ident, $name:ident => $target:ident($($arg:ident: $ty:ty),* $(,)?) -> $ok:ty) => {
        $(#[$meta])*
        pub async fn $name(&self, $($arg: $ty),*) -> Result<$ok, bae_library::LibraryError> {
            Ok(self.inner.$field.$target($($arg),*).await?)
        }
    };
}

struct AppServicesInner {
    manager: LibraryManager,
    /// The library's store, which the calls bae adds nothing to go to.
    store: bae_store::Store,
    /// The library's records, which the reads and writes bae adds nothing to
    /// go to.
    records: bae_records::Records,
    /// The library's people, profiles and personal collections, which the
    /// calls bae adds nothing to go to.
    profiles: bae_members::Profiles,
    /// The library's members and devices, whose administrator changes the
    /// calls bae adds nothing to go to.
    membership: bae_members::Membership,
    /// The library's sync status, whose storage-setup outcomes the calls bae
    /// adds nothing to are dismissed on.
    sync_status: bae_sync_status::SyncStatus,
    /// The library's views, for the reads a screen shows as they are.
    views: bae_views::LibraryViews,
    playback: PlaybackHandle,
    /// The cast picker's list, which casting writes and the picker reads.
    cast_picker: bae_playback::renderer::CastPicker,
    /// The import service, which also owns the identify driver and the
    /// extraction feeding it: one of each per library, reached through it.
    #[cfg(desktop)]
    import: ImportServiceHandle,
    /// Queue-wide identification, started as the library's services start:
    /// the queue runs whether or not anyone has the Import section open, and
    /// opening a view is not what starts it.
    #[cfg(desktop)]
    identification: IdentificationHandle,
    /// The catalogs import asks, whose Discogs signal writes closing the
    /// library waits for before its store closes.
    #[cfg(desktop)]
    catalogs: bae_import::CatalogSessions,
    /// The library's tile cache, which the viewer's pictures from outside
    /// the library are cut and read through.
    #[cfg(desktop)]
    tiles: bae_pictures::tile_cache::PictureTiles,
    /// The providers a person's page asks the catalogs through. A phone's
    /// page asks MusicBrainz, Wikidata and Wikipedia, and no Discogs: it
    /// stores no key.
    #[cfg(not(desktop))]
    providers: bae_catalogs::providers::Providers,
    /// Where a person's page fetches the picture a source shows, to keep it.
    remote_images: bae_catalogs::remote_image::RemoteImageCache,
}

impl Drop for AppServicesInner {
    /// Stop and join the playback and import worker threads when the last
    /// `AppServices` clone drops — i.e. when the app is torn down. Each runs on
    /// its own OS thread and, because a live command sender sits in this very
    /// struct, only stops on an explicit `Shutdown`; nothing else joins them.
    /// Until a thread exits it holds a `LibraryManager` clone, and through the
    /// shared coven handle that pins the store's exclusive open lock — so
    /// without joining *every* such thread the same library can't be reopened
    /// in-process. No-ops if [`AppServices::close`] or a playback `shutdown`
    /// already ran: each join handle is taken once.
    fn drop(&mut self) {
        self.playback.stop_and_join();
        #[cfg(desktop)]
        {
            // Before the import worker's join: the queue's in-flight
            // candidates are cancelled here, and a cancelled candidate writes
            // no row.
            self.identification.stop();
            self.import.stop_and_join();
        }
    }
}

/// The running application: library data layer + all service handles.
#[derive(Clone)]
pub struct AppServices {
    inner: Arc<AppServicesInner>,
}

impl std::fmt::Debug for AppServices {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppServices").field("manager", &self.inner.manager).finish_non_exhaustive()
    }
}

impl AppServices {
    pub fn new(
        manager: LibraryManager,
        store: bae_store::Store,
        records: bae_records::Records,
        profiles: bae_members::Profiles,
        membership: bae_members::Membership,
        sync_status: bae_sync_status::SyncStatus,
        views: bae_views::LibraryViews,
        playback: PlaybackHandle,
        cast_picker: bae_playback::renderer::CastPicker,
        #[cfg(desktop)] import: ImportServiceHandle,
        #[cfg(desktop)] identification: IdentificationHandle,
        #[cfg(desktop)] catalogs: bae_import::CatalogSessions,
        #[cfg(desktop)] tiles: bae_pictures::tile_cache::PictureTiles,
        #[cfg(not(desktop))] providers: bae_catalogs::providers::Providers,
        remote_images: bae_catalogs::remote_image::RemoteImageCache,
    ) -> Self {
        AppServices {
            inner: Arc::new(AppServicesInner {
                manager,
                store,
                records,
                profiles,
                membership,
                sync_status,
                views,
                playback,
                cast_picker,
                #[cfg(desktop)]
                import,
                #[cfg(desktop)]
                identification,
                #[cfg(desktop)]
                catalogs,
                #[cfg(desktop)]
                tiles,
                #[cfg(not(desktop))]
                providers,
                remote_images,
            }),
        }
    }

    /// Close the library: stop playback, saving where it was, then the
    /// identification queue and the import service, joining each worker, and
    /// close the store last. When this returns no service holds a file of the
    /// library, the track it was playing included, or the store's lock. The
    /// order is the one dropping the last handle to these services keeps;
    /// whichever runs first stops each worker, and the other finds it stopped.
    /// A step that panics is reported as a bug and fails the close, and the
    /// steps after it still run, the store's close among them.
    pub async fn close(&self) -> Result<(), bae_library::LibraryError> {
        self.close_reporting(&|_| ()).await
    }

    /// [`Self::close`], telling `steps` as each step starts.
    pub async fn close_reporting(
        &self,
        steps: &(dyn Fn(bae_library::ClosingStep) + Send + Sync),
    ) -> Result<(), bae_library::LibraryError> {
        let stopped = self.stop_workers(steps).await;
        let closed = self.inner.manager.close_reporting(steps).await;
        match (stopped, closed) {
            (Ok(()), closed) => closed,
            (Err(stopped), Ok(())) => Err(stopped),
            (Err(stopped), Err(closed)) => Err(bae_library::LibraryError::Cleanup {
                operation: Box::new(stopped),
                cleanup: Box::new(closed),
            }),
        }
    }

    /// Report a bug found in work on these services that has no caller to
    /// fail, such as closing a library whose handle was released, to the log
    /// and the platform's crash reporter.
    pub fn report_bug(&self, operation: &str, error: &dyn std::fmt::Display) {
        self.inner.manager.report_bug(operation, error);
    }

    /// Run `task` as the library's own work until it ends, `stop` is
    /// cancelled, or the library closes. Closing or removing the library ends
    /// it with the manager's other tasks, before the store closes, so it never
    /// reads a closed store. A panic in it is reported as a bug. A library
    /// that has closed starts nothing and says so.
    pub fn spawn_library_task(
        &self,
        task_name: &'static str,
        stop: bae_library::CancellationToken,
        task: impl std::future::Future<Output = ()> + Send + 'static,
    ) -> Result<(), bae_library::LibraryError> {
        self.inner.manager.spawn_stoppable_task(task_name, stop, task, |_| {})
    }

    /// Stop playback, then identification and import, telling `steps` as
    /// each starts.
    async fn stop_workers(
        &self,
        steps: &(dyn Fn(bae_library::ClosingStep) + Send + Sync),
    ) -> Result<(), bae_library::LibraryError> {
        steps(bae_library::ClosingStep::StoppingPlayback);
        self.inner.playback.shutdown().await;
        #[cfg(desktop)]
        {
            steps(bae_library::ClosingStep::StoppingImports);
            let identification = self.inner.identification.clone();
            let import = self.inner.import.clone();
            // Both joins block until their threads exit, so they run off the
            // runtime rather than stall one of its threads.
            self.inner
                .manager
                .blocking("stop identification and import", move || {
                    // Before the import worker's join, as in the drop: a
                    // cancelled candidate writes no row.
                    identification.stop();
                    import.stop_and_join();
                })
                .await?;
            // The calls that make them have stopped; the store is still open.
            self.inner.catalogs.wait_for_writes().await;
        }
        Ok(())
    }

    /// The library's preferences as stored now, as the settings screens read
    /// them.
    pub async fn config(&self) -> Result<bae_preferences::Config, bae_store::DbError> {
        self.inner.manager.config().await
    }

    /// The library's preferences as the settings screens read them: the
    /// first value at once, then one after each write that changes them.
    pub fn subscribe_config(&self) -> bae_store::live_query::LiveValues<bae_preferences::Config> {
        self.inner.manager.subscribe_config()
    }

    delegate_async!(#[doc = "How this device saves as stored now."] manager, save_settings => save_settings() -> Result<bae_preferences::SaveSettings, bae_store::DbError>);
    delegate_sync!(#[doc = "How this device saves: the first value at once, then one after each change."] manager, subscribe_save_settings => subscribe_save_settings() -> bae_store::live_query::LiveValues<bae_preferences::SaveSettings>);
    delegate_async!(#[doc = "The storage the library records for this device and person, as stored now."] manager, storage => storage() -> Result<bae_preferences::Storage, bae_store::DbError>);
    delegate_sync!(#[doc = "The recorded storage: the first value at once, then one after each change."] manager, subscribe_storage => subscribe_storage() -> bae_store::live_query::LiveValues<bae_preferences::Storage>);

    /// The save formats in menu order, with the one a save panel shows for
    /// the format `selected` chosen: that format while a row holds it, else
    /// the one the last save used. To select another format, set it on the
    /// same read.
    pub fn subscribe_save_choice(&self, selected: String) -> bae_library::LiveSaveChoice {
        self.inner.manager.subscribe_save_choice(selected)
    }

    /// The save preset `id`, which the format editor reads live: none once no
    /// preset has the id.
    pub fn subscribe_save_preset(
        &self,
        id: String,
    ) -> bae_store::live_query::LiveValues<Option<bae_preferences::SavePreset>> {
        self.inner.manager.subscribe_save_preset(id)
    }

    /// The part of the preferences `part` takes: the first value at once,
    /// then one after each write that changes it.
    pub fn follow_preferences<T: Clone + PartialEq + Send + 'static>(
        &self,
        part: impl Fn(bae_preferences::Preferences) -> T + Send + Sync + 'static,
    ) -> bae_store::live_query::LiveValues<T> {
        self.inner.manager.follow_preferences(part)
    }

    /// The artist sections of the album grid grouped by artist under `sort`:
    /// every artist's heading and where its albums start, the first value at
    /// once, then a new value after each write that changes the albums or
    /// artists the query reads.
    pub fn subscribe_album_sections(
        &self,
        sort: &[bae_views::AlbumSortCriterion],
    ) -> bae_store::live_query::LiveValues<Vec<bae_views::LibraryBrowseSection>> {
        self.inner.manager.values_until_closed(self.inner.views.subscribe_album_sections(sort))
    }

    /// Where the album `album_id`'s card is in the grid under `sort`: its
    /// card in the group of the artist `section` when that group holds one,
    /// else its first card. The first value comes at once, then one after
    /// each write that moves the card.
    pub fn subscribe_album_place(
        &self,
        sort: &[bae_views::AlbumSortCriterion],
        album_id: &str,
        group_by_artist: bool,
        section: Option<&str>,
    ) -> bae_store::live_query::LiveValues<Option<bae_views::album::AlbumPlace>> {
        self.inner.manager.values_until_closed(self.inner.views.subscribe_album_place(
            sort,
            album_id,
            group_by_artist,
            section,
        ))
    }

    /// Which of the albums the grid has selected are gone from the library,
    /// as one live query whose ids move in place as the selection changes; it
    /// starts with none.
    pub fn subscribe_album_selection(&self) -> bae_library::LiveAlbumSelection {
        let manager = &self.inner.manager;
        bae_library::LiveAlbumSelection::new(
            manager.until_closed(
                self.inner.views.subscribe_album_selection(std::collections::BTreeSet::new()),
            ),
            |read, gone| {
                Some(bae_library::AlbumSelectionSnapshot { requested: read.request.clone(), gone })
            },
        )
    }

    /// One live library search, pointed at a new query in place as the
    /// person types; it starts with no query.
    pub fn subscribe_library_search(&self) -> bae_views::LiveLibrarySearch {
        let query = self.inner.manager.until_closed(
            self.inner.views.subscribe_library_search(None, bae_views::SEARCH_RESULT_LIMIT),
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
        self.inner.playback.subscribe_progress()
    }

    delegate_async!(manager, preferences => preferences() -> Result<bae_preferences::Preferences, bae_store::DbError>);
    delegate_sync!(manager, library_path => library_path() -> std::path::PathBuf);
    delegate_sync!(store, store_id => store_id() -> coven::StoreId);
    delegate_async!(manager, ensure_mcp_token => ensure_mcp_token() -> Result<String, bae_library::LibraryError>);
    delegate_async!(manager, set_mcp_token => set_mcp_token(token: String) -> Result<(), bae_library::LibraryError>);
    delegate_async!(manager, set_mcp_config => set_mcp_config(config: bae_preferences::McpConfig) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(manager, get_subsonic_password => get_subsonic_password() -> Result<Option<String>, bae_library::LibraryError>);
    delegate_async!(manager, set_subsonic_password => set_subsonic_password(password: String) -> Result<(), bae_library::LibraryError>);
    delegate_async!(manager, set_subsonic_enabled => set_subsonic_enabled(enabled: bool) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(manager, set_subsonic_port => set_subsonic_port(port: u32) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(manager, set_subsonic_username => set_subsonic_username(username: String) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(manager, set_subsonic_network => set_subsonic_network(network: bae_preferences::SubsonicNetwork) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(manager, set_cast_enabled => set_cast_enabled(enabled: bool) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(manager, set_cast_transcode_format => set_cast_transcode_format(format: bae_preferences::CastTranscodeFormat) -> Result<(), bae_preferences::PreferencesError>);
    pub fn store_key_state(&self) -> Result<coven::StoreKeyState, bae_library::LibraryError> {
        Ok(self.inner.store.store_key_state()?)
    }
    delegate_async!(manager, set_max_concurrent_uploads => set_max_concurrent_uploads(n: u32) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(manager, set_max_concurrent_downloads => set_max_concurrent_downloads(n: u32) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(manager, set_side_pause_countdown => set_side_pause_countdown(countdown: bae_preferences::SidePauseCountdown) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(manager, set_show_remaining_time => set_show_remaining_time(enabled: bool) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(manager, set_library_full_width => set_library_full_width(enabled: bool) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(manager, set_album_head_detail => set_album_head_detail(detail: bae_preferences::AlbumHeadDetail) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(manager, set_ask_before_unpinning => set_ask_before_unpinning(enabled: bool) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(manager, set_identify_automatically => set_identify_automatically(enabled: bool) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(manager, set_import_when_identified => set_import_when_identified(enabled: bool) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(manager, set_import_destination => set_import_destination(destination: bae_preferences::ImportDestination) -> Result<(), bae_preferences::PreferencesError>);

    /// Ask, or stop asking, one metadata source — the switch on the Find online
    /// header and in Settings, which are two views of this one preference.
    ///
    /// Written here rather than delegated, because switching a source off is
    /// not only a preference: everything already asking it has to stop. The
    /// live searches close that source's part, dropping the results it had
    /// found and the answer it still has out; every live identify run is
    /// replaced by one that reads the list as it now stands, so no run is left
    /// waiting on the source nobody is asking. This is the one object that
    /// holds the config, the searches, and the runs, which is why the order
    /// lives here.
    ///
    /// Switching Discogs off also clears its key, the last thing done.
    ///
    /// Switching a source *on* re-runs nothing: the next run or search asks it.
    /// Re-dispatching a settled run because a source became available would
    /// throw away an answer the person is reading.
    pub async fn set_metadata_source_enabled(
        &self,
        source: bae_catalogs::catalog::LookupCatalog,
        enabled: bool,
    ) -> Result<(), MetadataSourceSwitchError> {
        self.inner.manager.set_metadata_source_enabled(source, enabled).await?;
        #[cfg(desktop)]
        {
            if !enabled {
                // Searches first: a landing that races the switch then finds a
                // part that has stopped looking, and is dropped.
                self.inner
                    .import
                    .stop_asking_source(source)
                    .await
                    .map_err(bae_library::LibraryError::from)?;
                // A run reads the provider list once, at its start, so every
                // run in flight is answering the list as it was. Each is
                // superseded by a run that reads the list as it now is — every
                // one of them, not only the candidate whose pane the switch was
                // flicked on, because a background run waiting on a source
                // nobody asks is exactly as wrong as the open one. A candidate
                // that already settled has no run to supersede; its next run
                // reads the list as it stands then.
                for key in self.inner.import.identifying_keys() {
                    self.inner.identification.rerun_identify(key);
                }
                // Switching Discogs off is how its key goes: the preference is
                // written (and any refusal made) before the key is cleared, so
                // a refused switch keeps the key, and a clear that fails is
                // told to the person, who switches it off again.
                if source == bae_catalogs::catalog::LookupCatalog::Discogs {
                    self.inner
                        .import
                        .remove_discogs_token()
                        .await
                        .map_err(bae_library::LibraryError::from)?;
                }
            }
        }
        Ok(())
    }

    delegate_async!(manager, add_save_preset => add_save_preset(preset: bae_preferences::SavePreset) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(manager, replace_save_preset => replace_save_preset(preset: bae_preferences::SavePreset) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(manager, delete_save_preset => delete_save_preset(id: String) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(manager, set_save_embed_cover => set_save_embed_cover(on: bool) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(manager, set_save_cover_file => set_save_cover_file(on: bool) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(manager, set_save_loudness_tags => set_save_loudness_tags(on: bool) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(manager, set_save_folder_pattern => set_save_folder_pattern(pattern: bae_preferences::SaveFolderPattern) -> Result<(), bae_preferences::PreferencesError>);
    delegate_async!(manager, set_save_filename_pattern => set_save_filename_pattern(pattern: bae_preferences::SaveFilenamePattern) -> Result<(), bae_preferences::PreferencesError>);
    pub async fn rename_library(
        &self,
        name: &bae_store::EnteredName,
    ) -> Result<(), bae_library::LibraryError> {
        Ok(self.inner.membership.rename_store(name.as_str()).await?)
    }
    pub async fn unlock_store_key(&self) -> Result<(), bae_library::LibraryError> {
        self.inner.store.unlock_store_key().await?;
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
        self.inner.manager.copy_behind().await
    }
    delegate_async!(manager, retry_now => retry_now() -> Result<impl std::future::Future<Output = bae_sync_status::SyncRetryOutcome> + Send + 'static, bae_library::LibraryError>);
    delegate_async!(manager, reconnect_sync => reconnect_sync() -> Result<(), bae_library::LibraryError>);
    delegate_sync!(store, cancel_storage_setup => cancel_storage_setup() -> coven::SetupCancellation);
    pub async fn dismiss_undone_storage_setup(
        &self,
        operation: coven::OperationId,
    ) -> Result<(), bae_library::LibraryError> {
        Ok(self.inner.sync_status.acknowledge_undone_storage_setup(operation).await?)
    }
    delegate_async!(manager, set_downloads_paused => set_downloads_paused(paused: bool) -> Result<(), bae_library::LibraryError>);
    delegate_async!(manager, cancel_download => cancel_download(release_id: &str) -> Result<(), bae_library::LibraryError>);
    delegate_async!(manager, retry_download => retry_download(release_id: &str) -> Result<(), bae_library::LibraryError>);
    delegate_async!(manager, retry_downloads => retry_downloads() -> Result<(), bae_library::LibraryError>);
    /// Order this device's names in the language `tag` (a language tag, such
    /// as the app's preferred language), as `Records::set_sort_language`
    /// does.
    pub async fn set_sort_language(&self, tag: &str) -> Result<(), bae_records::SortLanguageError> {
        self.inner.records.set_sort_language(tag).await
    }

    delegate_async!(manager, add_person_credit_name => add_person_credit_name(person_id: &str, name: &str) -> Result<(), bae_library::LibraryError>);
    delegate_async!(manager, rename_person_credit_name => rename_person_credit_name(person_id: &str, key: &str, name: &str) -> Result<(), bae_library::LibraryError>);
    delegate_lib!(records, remove_person_credit_name => remove_person_credit_name(person_id: &str, key: &str) -> ());
    delegate_async!(manager, edit_person => edit_person(person_id: &str, edit: bae_records::PersonEdit) -> Result<(), bae_library::LibraryError>);
    delegate_async!(manager, keep_person_picture => keep_person_picture(person_id: &str, bytes: Vec<u8>, origin_url: Option<String>) -> Result<String, bae_library::LibraryError>);
    delegate_async!(manager, set_main_person_picture => set_main_person_picture(person_id: &str, picture_id: &str) -> Result<(), bae_library::LibraryError>);
    delegate_async!(manager, remove_person_picture => remove_person_picture(person_id: &str, picture_id: &str) -> Result<(), bae_library::LibraryError>);
    delegate_async!(manager, merge_people => merge_people(person_id: &str, other_id: &str, kept: bae_records::KeptName) -> Result<(), bae_library::LibraryError>);
    delegate_view!(album_ids_between => album_ids_between(sort: &[bae_views::AlbumSortCriterion], group_by_artist: bool, from: bae_views::album::AlbumCard<'_>, to: bae_views::album::AlbumCard<'_>) -> Vec<String>);
    delegate_view!(albums_in_browse_order => albums_in_browse_order(sort: &[bae_views::AlbumSortCriterion], album_ids: Vec<String>, group_by_artist: bool) -> Vec<bae_views::album_detail::AlbumSummary>);
    delegate_view!(find_release_track_list => find_release_track_list(release_id: &str) -> Option<bae_views::album_detail::AlbumTrackList>);
    delegate_view!(find_album_item => find_album_item(album_id: &str) -> Option<bae_views::album_detail::AlbumSummary>);
    delegate_view!(find_composer_item => find_composer_item(person_id: &str) -> Option<bae_views::DbComposerSummary>);
    delegate_view!(find_work_item => find_work_item(work_id: &str) -> Option<bae_views::DbWorkSummary>);
    delegate_view!(find_release_detail => find_release_detail(release_id: &str) -> Option<bae_views::album_detail::ReleaseDetail>);
    delegate_view!(#[cfg(any(test, feature = "test-utils"))] get_albums => get_albums(sort: &[bae_views::AlbumSortCriterion]) -> Vec<bae_records::DbAlbum>);

    delegate_lib!(records, served_album => served_album(release_id: &str) -> Option<bae_records::records::served::DbServedAlbum>);
    delegate_lib!(records, served_song => served_song(track_id: &str) -> Option<bae_records::records::served::DbServedSong>);
    delegate_view!(served_artists => served_artists() -> Vec<bae_views::served::DbServedArtist>);
    delegate_view!(served_artist => served_artist(person_id: &str) -> Option<(bae_views::served::DbServedArtist, Vec<bae_records::records::served::DbServedRelease>)>);
    delegate_view!(served_album_list => served_album_list(order: bae_views::served::ServedAlbumOrder, page: bae_store::ListPage) -> Vec<bae_records::records::served::DbServedRelease>);
    delegate_view!(served_search => served_search(request: bae_views::served::ServedSearchRequest) -> bae_views::served::DbServedSearch);
    delegate_async!(manager, read_image_bytes => read_image_bytes(image: &bae_records::ImageRef, pixels: Option<u32>) -> Result<Option<Vec<u8>>, bae_library::LibraryError>);
    delegate_async!(manager, read_library_image => read_library_image(id: &str, image_type: &bae_records::LibraryImageType) -> Result<Option<bae_library::LibraryImage>, bae_library::LibraryError>);
    delegate_async!(manager, read_gallery_bytes => read_gallery_bytes(release_id: &str, source: &bae_records::GallerySource, pixels: u32) -> Result<Vec<u8>, bae_library::LibraryError>);
    delegate_async!(#[cfg(desktop)] manager, read_release_document => read_release_document(release_id: &str, file_id: &str) -> Result<String, bae_library::LibraryError>);
    delegate_async!(manager, read_cover_image_bytes => read_cover_image_bytes(release_id: &str) -> Result<Option<Vec<u8>>, bae_library::LibraryError>);
    /// The audio of the track `track_id`; `None` when the library holds no
    /// such track.
    pub async fn resolve_track_audio(
        &self,
        track_id: &str,
    ) -> Result<Option<bae_records::ResolvedTrackAudio>, bae_library::LibraryError> {
        match bae_records::ResolvedTrackAudio::resolve(&self.inner.records, track_id).await {
            Ok(audio) => Ok(Some(audio)),
            Err(bae_records::TrackAudioError::TrackNotFound(_)) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }
    delegate_async!(manager, resolve_to_track_ids => resolve_to_track_ids(ids: &[String]) -> Result<Vec<String>, bae_library::LibraryError>);
    delegate_async!(manager, get_playback_track_info => get_playback_track_info(track_id: &str) -> Result<bae_playback::PlaybackTrackInfo, bae_library::LibraryError>);
    delegate_async!(#[cfg(desktop)] manager, change_cover => change_cover(release_id: &str, selection: bae_library::CoverSelection) -> Result<(), bae_library::LibraryError>);
    delegate_lib!(records, set_album_primary_release => set_album_primary_release(album_id: &str, primary_release_id: &str) -> ());
    delegate_async!(manager, unpin_releases => unpin_releases(release_ids: &[String]) -> Result<(), bae_library::LibraryError>);
    delegate_async!(manager, clear_cache => clear_cache() -> Result<(), bae_library::LibraryError>);
    delegate_async!(manager, set_cache_limit => set_cache_limit(limit: bae_records::CacheLimit) -> Result<(), bae_library::LibraryError>);
    delegate_async!(manager, delete_data_from_before_reset => delete_data_from_before_reset() -> Result<(), bae_library::LibraryError>);
    delegate_values!(subscribe_device_storage => subscribe_device_storage() -> bae_library::DeviceStorage);
    delegate_async!(manager, upload_releases => upload_releases(release_ids: &[String]) -> Result<bae_library::UploadReleasesOutcome, bae_library::LibraryError>);
    delegate_async!(#[cfg(desktop)] manager, move_releases_to_this_device => move_releases_to_this_device(release_ids: Vec<String>, folder: &std::path::Path) -> Result<(), bae_library::LibraryError>);
    delegate_async!(manager, delete_release => delete_release(release_id: &str) -> Result<(), bae_library::LibraryError>);
    delegate_async!(manager, delete_album => delete_album(album_id: &str) -> Result<(), bae_library::LibraryError>);
    delegate_async!(manager, use_access_key => use_access_key(access_key_id: String, secret_access_key: coven::SecretText, cancel: &tokio::sync::watch::Receiver<bool>) -> bae_library::AccessKeyOutcome);
    delegate_async!(manager, save_s3_config => save_s3_config(data: bae_library::sync::S3ConfigData, steps: bae_library::StorageSetupSteps<'_>) -> Result<coven::StorageSetup, bae_library::LibraryError>);
    delegate_async!(manager, generate_restore_code => generate_restore_code() -> Result<bae_library::sync::restore_code::RestoreCodeShare, bae_library::LibraryError>);
    delegate_lib!(membership, remove_member => remove_member(member: &coven::MemberId) -> ());
    delegate_values!(subscribe_members => subscribe_members() -> bae_members::membership::Members);
    delegate_async!(membership, this_device_name => this_device_name() -> Result<String, bae_store::DbError>);
    delegate_sync!(manager, hold_invite_screen_sync => hold_invite_screen_sync() -> coven::SyncOftenGuard);
    delegate_async!(manager, add_device => add_device() -> Result<bae_library::sync::membership::AddingDevice, bae_library::LibraryError>);
    delegate_values!(follow_add_device => follow_add_device(pairing: coven::AddDeviceId) -> Option<coven::AddDeviceStatus>);
    delegate_async!(manager, approve_add_device => approve_add_device(request: &coven::AddDeviceRequest) -> Result<(), bae_library::LibraryError>);
    delegate_async!(manager, decline_add_device => decline_add_device(request: &coven::AddDeviceRequest) -> Result<(), bae_library::LibraryError>);
    delegate_async!(manager, end_add_device => end_add_device(pairing: coven::AddDeviceId) -> Result<(), bae_library::LibraryError>);
    delegate_async!(manager, remove_device => remove_device(device: coven::DeviceId) -> Result<bae_library::DeviceRemoval, bae_library::LibraryError>);
    delegate_async!(manager, confirm_device_cut_off => confirm_device_cut_off(device: coven::DeviceId) -> Result<bae_library::DeviceCutOff, bae_library::LibraryError>);
    delegate_lib!(membership, set_member_role => set_member_role(member: &coven::MemberId, role: coven::MemberRole) -> ());
    delegate_values!(subscribe_admin_changes => subscribe_admin_changes(place: bae_members::admin_change::AdminChangePlace) -> bae_members::admin_change::AdminChanges);
    delegate_lib!(membership, acknowledge_admin_change => acknowledge_admin_change(operation: coven::OperationId) -> ());
    delegate_lib!(membership, invite_member => invite_member(role: coven::MemberRole, access: coven::InviteAccess, lifetime: coven::InviteLifetime) -> coven::InviteId);
    /// This device's open invites, each with the pending record of its
    /// operation when coven holds one.
    pub fn subscribe_invites(
        &self,
    ) -> bae_store::live_query::LiveValues<Vec<bae_views::InviteEntry>> {
        self.inner.manager.values_until_closed(self.inner.views.subscribe_invites())
    }

    /// The open invite `invite`, live: none once it has ended.
    pub fn subscribe_invite(
        &self,
        invite: coven::InviteId,
    ) -> bae_store::live_query::LiveValues<Option<bae_views::OpenInvite>> {
        self.inner.manager.values_until_closed(self.inner.views.subscribe_invite(invite))
    }

    /// The first of this device's open invites whose join request waits for
    /// the admin's decision, other than those in `closed`, live.
    pub fn subscribe_waiting_join_request(
        &self,
        closed: Vec<coven::InviteId>,
    ) -> bae_store::live_query::LiveValues<Option<bae_views::OpenInvite>> {
        self.inner.manager.values_until_closed(self.inner.views.subscribe_waiting_request(closed))
    }
    delegate_lib!(membership, dismiss_refused_invite => dismiss_refused_invite(operation: coven::OperationId) -> ());
    delegate_lib!(membership, approve_join_request => approve_join_request(request: &coven::JoinRequest) -> ());
    delegate_lib!(store, decline_join_request => decline_join_request(request: &coven::JoinRequest) -> ());
    delegate_async!(manager, cancel_invite => cancel_invite(invite: &coven::InviteId) -> Result<(), bae_library::LibraryError>);

    delegate_async!(manager, retry_outbox_now => retry_outbox_now() -> Result<(), bae_library::LibraryError>);
    delegate_async!(manager, cancel_release_transition => cancel_release_transition(release_id: &str) -> Result<(), bae_library::LibraryError>);
    delegate_lib!(store, set_sync_paused => set_uploads_paused(paused: bool) -> ());
    delegate_lib!(store, set_unmetered_only => set_unmetered_only(unmetered_only: bool) -> ());
    delegate_async!(manager, enqueue_pins => enqueue_pins(release_ids: Vec<String>) -> Result<(), bae_library::LibraryError>);
    delegate_async!(manager, use_cloudkit => use_cloudkit(steps: bae_library::StorageSetupSteps<'_>) -> Result<coven::StorageSetup, bae_library::LibraryError>);
    delegate_async!(#[cfg(feature = "oauth-providers")] manager, sign_in => sign_in(provider: coven::CloudProvider) -> Result<(), bae_library::LibraryError>);
    delegate_async!(#[cfg(feature = "oauth-providers")] manager, sign_in_again => sign_in_again(steps: bae_library::StorageSetupSteps<'_>) -> Result<coven::StorageSetup, bae_library::LibraryError>);
    delegate_async!(#[cfg(feature = "oauth-providers")] manager, setup_oauth_storage => setup_oauth_storage(storage: coven::StorageConfig, steps: bae_library::StorageSetupSteps<'_>) -> Result<coven::StorageSetup, bae_library::LibraryError>);
    delegate_lib!(#[cfg(feature = "oauth-providers")] store, onedrive_root => onedrive_root() -> coven::StorageFolder);
    delegate_lib!(#[cfg(feature = "oauth-providers")] store, onedrive_folders => onedrive_folders(parent: &coven::StorageConfig) -> Vec<coven::StorageFolder>);
    delegate_lib!(#[cfg(feature = "oauth-providers")] store, create_onedrive_folder => create_onedrive_folder(parent: &coven::StorageConfig, name: &str) -> coven::StorageFolder);
    delegate_lib!(#[cfg(feature = "oauth-providers")] store, dropbox_shared_folders => dropbox_shared_folders() -> Vec<coven::StorageFolder>);
    delegate_lib!(#[cfg(feature = "oauth-providers")] store, create_dropbox_shared_folder => create_dropbox_shared_folder(name: &str) -> coven::StorageFolder);
    delegate_async!(manager, get_album_id_for_release => get_album_id_for_release(release_id: &str) -> Result<String, bae_library::LibraryError>);
    delegate_async!(#[cfg(desktop)] manager, open_release_edit => open_release_edit(release_id: &str) -> Result<bae_import::ReleaseEditForm, bae_library::LibraryError>);
    delegate_async!(#[cfg(desktop)] manager, apply_release_edit_catalog => apply_release_edit_catalog(form: bae_import::ReleaseEditForm, link: &bae_identify::PressingLink, steps: &bae_import::CatalogApplySteps) -> Result<bae_import::ReleaseEditForm, bae_library::LibraryError>);
    delegate_async!(#[cfg(desktop)] manager, clear_release_edit => clear_release_edit(form: bae_import::ReleaseEditForm) -> Result<bae_import::ReleaseEditForm, bae_library::LibraryError>);
    delegate_async!(#[cfg(desktop)] manager, save_release_edit => save_release_edit(form: bae_import::ReleaseEditForm, gone: bae_library::GonePick, lost: bae_library::LostTrackData) -> Result<bae_import::ReleaseEditForm, bae_library::LibraryError>);
    delegate_sync!(#[cfg(desktop)] manager, subscribe_release_edit_head => subscribe_release_edit_head() -> bae_library::LiveReleaseEditPart<Option<bae_import::ReleaseEditHead>>);
    delegate_sync!(#[cfg(desktop)] manager, subscribe_release_edit_album_artists => subscribe_release_edit_album_artists() -> bae_library::LiveReleaseEditPart<Option<bae_import::ArtistField>>);
    delegate_sync!(#[cfg(desktop)] manager, subscribe_release_edit_tracks => subscribe_release_edit_tracks() -> bae_library::LiveReleaseEditPart<Option<Vec<bae_import::TrackTableSide>>>);
    delegate_sync!(#[cfg(desktop)] manager, subscribe_release_edit_files => subscribe_release_edit_files() -> bae_library::LiveReleaseEditPart<Option<Vec<bae_import::MappingFileRow>>>);
    delegate_sync!(#[cfg(desktop)] manager, subscribe_release_edit_images => subscribe_release_edit_images() -> bae_library::LiveReleaseEditPart<Option<Vec<bae_import::ReleaseImage>>>);
    delegate_sync!(#[cfg(desktop)] manager, subscribe_release_edit_filed_album => subscribe_release_edit_filed_album() -> bae_library::LiveReleaseEditPart<Option<bae_import::DraftAlbum>>);
    delegate_sync!(#[cfg(desktop)] manager, subscribe_release_edit_files_to_read => subscribe_release_edit_files_to_read() -> bae_library::LiveReleaseEditPart<Option<Vec<String>>>);

    /// `form` with what the release's audio files and CUE sheets on this
    /// device say about it in place of its values, read as the import reads
    /// a folder's tags; the records, the sides picked for CUE sheets and the
    /// album pick stay as they are, and nothing is written until a save.
    #[cfg(desktop)]
    pub async fn apply_release_edit_file_tags(
        &self,
        form: bae_import::ReleaseEditForm,
    ) -> Result<bae_import::ReleaseEditForm, bae_import::ImportError> {
        let values = self.inner.import.release_file_tag_values(&form).await?;
        Ok(form.applying_values(values))
    }

    delegate_async!(#[cfg(desktop)] manager, enqueue_export => enqueue_export(release_id: &str, target_dir: std::path::PathBuf) -> Result<(), bae_library::LibraryError>);
    delegate_async!(#[cfg(desktop)] manager, enqueue_release_save => enqueue_release_save(release_id: &str, target_dir: std::path::PathBuf, preset_id: &str) -> Result<(), bae_library::LibraryError>);
    delegate_async!(#[cfg(desktop)] manager, save_track => save_track(track_id: &str, output_path: &std::path::Path, preset_id: &str) -> Result<(), bae_library::LibraryError>);
    delegate_async!(#[cfg(desktop)] manager, save_track_suggested_name => save_track_suggested_name(track_id: &str) -> Result<String, bae_library::LibraryError>);
    delegate_async!(#[cfg(desktop)] manager, apply_release_metadata_user_edit => apply_release_metadata_user_edit(release_id: &str, edit: &bae_import::ReleaseMetadataEdit) -> Result<(), bae_library::LibraryError>);
    delegate_async!(#[cfg(desktop)] manager, change_release_pressing_fact => change_release_pressing_fact(release_id: &str, edit: bae_import::PressingFactEdit) -> Result<(), bae_library::LibraryError>);
    delegate_view!(find_release_track => find_release_track(release_id: &str, track_id: &str) -> Option<bae_views::album_detail::ListedTrack>);
    delegate_view!(search_library => search_library(query: &bae_views::LibrarySearchQuery) -> bae_views::album_detail::SearchResults);
    delegate_view!(search_top_playable => search_top_playable(query: &bae_views::LibrarySearchQuery) -> Option<bae_views::DbTopPlayable>);
    delegate_async!(#[cfg(desktop)] manager, set_outputs_paused => set_outputs_paused(paused: bool) -> Result<(), bae_library::LibraryError>);
    delegate_async!(#[cfg(desktop)] manager, cancel_output => cancel_output(release_id: &str) -> Result<(), bae_library::LibraryError>);

    delegate_async!(#[cfg(any(test, feature = "test-utils"))] manager, is_sync_configured => is_sync_configured() -> Result<bool, bae_library::LibraryError>);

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
        self.inner.playback.set_volume(volume)
    }

    /// Set how the queue repeats, sent at this call; the future answers once it is set or why it is not.
    pub fn playback_set_repeat_mode(
        &self,
        mode: bae_playback::RepeatMode,
    ) -> impl std::future::Future<Output = Result<(), bae_playback::QueueEditError>> + Send + 'static
    {
        self.inner.playback.set_repeat_mode(mode)
    }

    /// Shuffle the context lane or put it back in order, sent at this call; the future answers once it is done or why it is not.
    pub fn playback_set_shuffle(
        &self,
        on: bool,
    ) -> impl std::future::Future<Output = Result<(), bae_playback::QueueEditError>> + Send + 'static
    {
        self.inner.playback.set_shuffle(on)
    }

    /// Add tracks to the end of Up Next. This call sends the command at once;
    /// the future returns the number of tracks added, or the error that stopped
    /// them all.
    pub fn playback_add_to_queue(
        &self,
        tracks: bae_records::TrackList,
    ) -> impl std::future::Future<Output = Result<usize, bae_playback::QueueEditError>> + Send + 'static
    {
        self.inner.playback.add_to_queue(tracks)
    }

    /// Add tracks to the front of Up Next. This call sends the command at once;
    /// the future returns the number of tracks added, or the error that stopped
    /// them all.
    pub fn playback_add_next(
        &self,
        tracks: bae_records::TrackList,
    ) -> impl std::future::Future<Output = Result<usize, bae_playback::QueueEditError>> + Send + 'static
    {
        self.inner.playback.add_next(tracks)
    }

    /// Add a release's tracks to the end of Up Next. This call sends the
    /// command at once; the future returns the number of tracks added, or the
    /// error that stopped them all.
    pub fn playback_add_release_to_queue(
        &self,
        release_id: String,
    ) -> impl std::future::Future<Output = Result<usize, bae_playback::QueueEditError>> + Send + 'static
    {
        self.inner.playback.add_release_to_queue(release_id)
    }

    /// Add a release's tracks to the front of Up Next. This call sends the
    /// command at once; the future returns the number of tracks added, or the
    /// error that stopped them all.
    pub fn playback_add_release_next(
        &self,
        release_id: String,
    ) -> impl std::future::Future<Output = Result<usize, bae_playback::QueueEditError>> + Send + 'static
    {
        self.inner.playback.add_release_next(release_id)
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
        self.inner.playback.insert_in_queue(track_ids, index)
    }

    /// Remove a queue entry, sent at this call, in order with the playback
    /// commands sent before and after it; an entry no longer queued is
    /// already gone, and the future answers `Ok`.
    pub fn playback_remove_entry(
        &self,
        entry_id: bae_playback::QueueEntryId,
    ) -> impl std::future::Future<Output = Result<(), bae_playback::QueueEditError>> + Send + 'static
    {
        self.inner.playback.remove_entry(entry_id)
    }

    /// Empty Up Next, sent at this call; the future answers once it is empty
    /// or why it isn't.
    pub fn playback_clear_up_next(
        &self,
    ) -> impl std::future::Future<Output = Result<(), bae_playback::QueueEditError>> + Send + 'static
    {
        self.inner.playback.clear_up_next()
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
        self.inner.playback.reorder_entry(entry_id, lane, position)
    }

    /// Drop the context lane, sent at this call; the future answers once it
    /// is dropped or why it isn't.
    pub fn playback_clear_playing_from(
        &self,
    ) -> impl std::future::Future<Output = Result<(), bae_playback::QueueEditError>> + Send + 'static
    {
        self.inner.playback.clear_playing_from()
    }

    /// Skip to a queue entry, sent at this call; the future answers once its
    /// track is loading; an entry no longer queued is skipped to by no one, and
    /// the future answers `Ok`.
    pub fn playback_skip_to_entry(
        &self,
        entry_id: bae_playback::QueueEntryId,
    ) -> impl std::future::Future<Output = Result<(), bae_playback::QueueEditError>> + Send + 'static
    {
        self.inner.playback.skip_to_entry(entry_id)
    }

    delegate_async!(playback, playback_save_state => save_state() -> ());

    /// The coven file `file`'s bytes, `size` long, read into a buffer from the start;
    /// see [`LibraryManager::open_release_file_stream`].
    pub async fn open_release_file_stream(
        &self,
        file: coven::FileId,
        size: u64,
    ) -> bae_audio::sparse_buffer::SharedSparseBuffer {
        self.inner.manager.open_release_file_stream(file, size).await
    }

    /// `audio`'s stream, open for one decode start to finish; see
    /// [`LibraryManager::open_track_decode`].
    pub async fn open_track_decode(
        &self,
        audio: &bae_records::ResolvedTrackAudio,
    ) -> Result<bae_library::TrackDecode, bae_library::LibraryError> {
        self.inner.manager.open_track_decode(audio).await
    }

    // The sync status, each value read from its tables in one go.
    delegate_values!(subscribe_sync_status => subscribe_sync_status() -> bae_sync_status::SyncStatusSnapshot);

    // What the activity indicator shows and each line of the Activity panel,
    // each its own live query.
    pub fn subscribe_sync_indicator(
        &self,
    ) -> bae_store::live_query::LiveValues<bae_views::SyncIndicator> {
        self.inner.manager.values_until_closed(self.inner.views.subscribe_sync_indicator())
    }

    pub fn subscribe_syncing(&self) -> bae_store::live_query::LiveValues<bool> {
        self.inner.manager.values_until_closed(self.inner.views.subscribe_syncing())
    }

    pub fn subscribe_uploading_line(
        &self,
    ) -> bae_store::live_query::LiveValues<Option<bae_views::UploadQueueActivity>> {
        self.inner.manager.values_until_closed(self.inner.views.subscribe_uploading_line())
    }

    pub fn subscribe_pinning_line(
        &self,
    ) -> bae_store::live_query::LiveValues<Option<bae_views::DownloadQueueActivity>> {
        self.inner.manager.values_until_closed(self.inner.views.subscribe_pinning_line())
    }

    pub fn subscribe_moving_to_this_device_line(
        &self,
    ) -> bae_store::live_query::LiveValues<Option<bae_views::DownloadQueueActivity>> {
        self.inner
            .manager
            .values_until_closed(self.inner.views.subscribe_moving_to_this_device_line())
    }

    delegate_lib!(store, library_name => store_name() -> String);
    pub fn subscribe_library_name(&self) -> bae_store::live_query::LiveValues<String> {
        self.inner.manager.values_until_closed(self.inner.store.subscribe_store_name())
    }

    /// Whether the person paused uploads: the first value at once, then one
    /// after each change.
    pub fn subscribe_uploads_paused(&self) -> bae_store::live_query::LiveValues<bool> {
        self.inner.manager.values_until_closed(self.inner.views.subscribe_uploads_paused())
    }

    /// `source`'s values as a surface pulls them: the first at once, then
    /// each the source follows with, until the surface cancels or the
    /// library closes.
    pub fn follow_source<T: Clone + PartialEq + Send + 'static>(
        &self,
        source: impl bae_store::live_query::IntoLiveSource<T>,
    ) -> bae_store::live_query::LiveValues<T> {
        self.inner.manager.values_until_closed(source)
    }

    /// Whether files move only on unmetered networks: the first value at
    /// once, then one after each change.
    pub fn subscribe_unmetered_only(&self) -> bae_store::live_query::LiveValues<bool> {
        self.inner.manager.values_until_closed(self.inner.views.subscribe_unmetered_only())
    }

    delegate_lib!(store, is_sync_paused => uploads_paused() -> bool);

    delegate_sync!(manager, watch_outbox_transfers => watch_outbox_transfers() -> bae_library::OutboxTransfersWatch);
    delegate_sync!(manager, watch_activity_bars => watch_activity_bars() -> bae_library::ActivityBarsWatch);
    delegate_sync!(manager, watch_upload_file_transfers => watch_upload_file_transfers() -> bae_library::FileTransfersWatch);
    delegate_sync!(manager, watch_pin_file_transfers => watch_pin_file_transfers() -> bae_library::FileTransfersWatch);

    /// Set how playback evens out loudness on this device. The setting is
    /// written first, then playback applies it at once to the track playing
    /// and the one staged after it.
    pub async fn set_replay_gain_mode(
        &self,
        mode: bae_preferences::ReplayGainMode,
    ) -> Result<(), bae_preferences::PreferencesError> {
        self.inner.manager.set_replay_gain_mode(mode).await?;
        self.inner.playback.set_replay_gain_mode(mode);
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
        self.inner.manager.set_pause_between_sides(enabled).await?;
        if enabled {
            self.inner.playback.reevaluate_side_pause_staging();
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
mod source_pictures_kept;
mod sources_watch;
pub use sources_watch::SourcesWatch;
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
