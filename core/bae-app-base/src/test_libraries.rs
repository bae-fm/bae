//! Test libraries for the tests of this crate and the crates above it: a
//! library opened as the app opens one, the services a test starts over it,
//! the runtime the tests around them need, playback on a capture device,
//! profiles, a library over in-memory storage, a release imported into a
//! fresh library, the devices of one person's library syncing over shared
//! storage, and a household of two people.

mod devices;
mod household;
#[cfg(desktop)]
pub mod kept_computer;
mod open;
mod playback;
mod profiles;
mod records;
mod replacements;
mod storage;

pub use crate::manager::all_files_kept;
#[cfg(test)]
pub(crate) use devices::run_first_device_test;
pub use devices::{run_library_test, run_two_device_test, TestDevice, TwoDevices};
pub use household::{installation_in, loaded, on_app_runtime, Household, Invited, GUEST_ACCOUNT};
pub use open::{runtime_with_open_library, start_services, start_services_on};
pub use playback::{
    start_capture_playback, start_manual_playback, start_manual_playback_with_clock,
};
pub use profiles::own_profile;
#[cfg(test)]
pub(crate) use records::insert_local_release_in_album;
pub use records::{
    insert_local_release_with_files, insert_release, insert_release_with_queued_uploads,
    seeded_artist_id, seeded_release_library, test_album, test_release, SeededReleaseLibrary,
    SEEDED_RELEASE_ID, TEST_RELEASE_FOLDER,
};
pub use replacements::{
    connected_copy, connected_library, keys_replaced_elsewhere, owner_key, stop_once,
    stop_once_recorded, stop_reset, stopped_reset, stopped_restore, KeysReplacedElsewhere,
    RegisteringSeen,
};
#[cfg(test)]
pub(crate) use storage::download_queue_until;
pub use storage::{
    connect_storage, move_to_this_device_and_wait, remove_uploaded_file, storage_library,
    storage_library_with_installation, storage_library_within, StorageLibraryCopy,
};

use crate::{CancellationToken, LibraryManager};
use bae_diagnostics::Diagnostics;
use bae_import::{CatalogSessions, ImportServiceHandle};
use bae_local_cache::images::RemoteImageCache;
use bae_store::Store;
use bae_sync_status::SyncStatus;
use bae_util::test_files::TestFolder;
use coven::{ClockRef, IdSourceRef};
use std::sync::Arc;

pub use bae_store::TestSources;

/// An open test library: its manager, and what the app would hand the
/// library's services beside it. A test starts the services it needs over it,
/// each over the same store, catalog sessions and image cache.
pub struct TestLibrary {
    manager: LibraryManager,
    transfers: bae_transfers::Transfers,
    store: Store,
    preferences: bae_preferences::PreferencesRow,
    records: bae_records::Records,
    cover_lists: bae_records::ReleaseCoverLists,
    profiles: bae_members::Profiles,
    membership: bae_members::Membership,
    sync_status: SyncStatus,
    catalogs: CatalogSessions,
    import_tables: bae_import::tables::ImportTables,
    import_list: bae_import::import_list::ImportList,
    closing: CancellationToken,
    clock: ClockRef,
    ids: IdSourceRef,
    diagnostics: Diagnostics,
    remote_images: RemoteImageCache,
    tiles: bae_local_cache::tiles::PictureTiles,
}

impl TestLibrary {
    /// Open the library over `store`, on the clock and ids it was built on,
    /// asking
    /// `providers`, which were built on `http`, reporting nowhere.
    pub async fn open(
        store: Store,
        app_dir: bae_app_dir::AppDir,
        providers: bae_catalogs::providers::Providers,
        http: bae_util::http::Http,
    ) -> Self {
        Self::open_with(store, app_dir, providers, http, Diagnostics::noop()).await
    }

    /// Open the library over `store` through the app's opening step, on
    /// the clock and ids `store` was built from, reporting to `diagnostics`. `http` is the transport
    /// `providers` were built on. The catalog sessions, the image cache over
    /// `http` and the closing token are built here, as the bootstrap builds
    /// them from the one transport it holds.
    #[expect(
        clippy::disallowed_methods,
        reason = "test code: it takes the runtime the test runs on"
    )]
    pub async fn open_with(
        store: Store,
        app_dir: bae_app_dir::AppDir,
        providers: bae_catalogs::providers::Providers,
        http: bae_util::http::Http,
        diagnostics: Diagnostics,
    ) -> Self {
        let clock = store.test_sources().clock().clone();
        let ids = store.test_sources().ids().clone();
        let full_disk = Arc::new(bae_sync_status::FullDiskWriter::new(
            store.clone(),
            diagnostics.clone(),
            tokio::runtime::Handle::current(),
        ));
        let diagnostics = diagnostics.telling_full_disks_to(full_disk.clone());
        let remote_images = RemoteImageCache::for_test(http, store.clone(), diagnostics.clone());
        let preferences = bae_preferences::PreferencesRow::new(store.clone());
        let records = bae_records::Records::new(store.clone(), ids.clone());
        let cover_lists = bae_records::ReleaseCoverLists::new(store.clone());
        let profiles =
            bae_members::Profiles::new(store.clone(), store.test_sources().files().clone());
        let membership = bae_members::Membership::new(store.clone());
        let sync_status = SyncStatus::new(store.clone());
        let catalogs = CatalogSessions::new(
            providers,
            store.clone(),
            preferences.clone(),
            diagnostics.clone(),
            tokio::runtime::Handle::current(),
        );
        let import_tables = bae_import::tables::ImportTables::new(store.clone());
        let import_list = bae_import::import_list::ImportList::new(store.clone());
        let closing = CancellationToken::new();
        let tiles = bae_local_cache::tiles::PictureTiles::for_test(
            store.clone(),
            diagnostics.clone(),
            tokio::runtime::Handle::current(),
        );
        let (manager, transfers) = crate::open_library_manager(
            store.clone(),
            preferences.clone(),
            records.clone(),
            profiles.clone(),
            sync_status.clone(),
            full_disk,
            closing.clone(),
            app_dir,
            clock.clone(),
            ids.clone(),
            store.test_sources().files().clone(),
            diagnostics.clone(),
            tokio::runtime::Handle::current(),
            tiles.clone(),
            remote_images.clone(),
        )
        .await
        .expect("open the test library");
        Self {
            manager,
            transfers,
            store,
            preferences,
            records,
            cover_lists,
            profiles,
            membership,
            sync_status,
            catalogs,
            import_tables,
            import_list,
            closing,
            clock,
            ids,
            diagnostics,
            remote_images,
            tiles,
        }
    }

    /// The library's manager.
    pub fn manager(&self) -> &LibraryManager {
        &self.manager
    }

    /// The library's transfers.
    pub fn transfers(&self) -> &bae_transfers::Transfers {
        &self.transfers
    }

    /// Make a playlist of `tracks` as the apps' service does, minting the ids
    /// its entries are named by from the library's id source.
    pub async fn create_playlist(
        &self,
        name: &str,
        sharing: bae_members::profiles::Sharing,
        tracks: impl Into<bae_records::TrackList>,
    ) -> Result<uuid::Uuid, bae_members::collections::CollectionError> {
        let tracks = tracks.into();
        let positions = bae_members::Profiles::minted_positions(&self.ids, &tracks);
        let playlist = self
            .profiles
            .create_playlist(self.ids.new_id(), name, sharing, positions, tracks)
            .await?;
        Ok(playlist.id)
    }

    /// Add `track` to the end of `playlist`, returning the entry's id.
    pub async fn append_playlist_entry(
        &self,
        playlist: uuid::Uuid,
        track: String,
    ) -> Result<uuid::Uuid, bae_members::collections::CollectionError> {
        let position = self.ids.new_id();
        self.profiles.append_playlist_entry(playlist, position, track).await?;
        Ok(position)
    }

    /// Add `tracks` to the end of `playlist` in the list's order.
    pub async fn append_playlist_entries(
        &self,
        playlist: uuid::Uuid,
        tracks: impl Into<bae_records::TrackList>,
    ) -> Result<(), bae_members::collections::CollectionError> {
        let tracks = tracks.into();
        let positions = bae_members::Profiles::minted_positions(&self.ids, &tracks);
        self.profiles.append_playlist_entries(playlist, positions, tracks).await
    }

    /// Add `tracks` at `place` in `playlist` in the list's order.
    pub async fn insert_playlist_entries(
        &self,
        playlist: uuid::Uuid,
        tracks: impl Into<bae_records::TrackList>,
        place: bae_members::collections::InsertPlace,
    ) -> Result<(), bae_members::collections::CollectionError> {
        let tracks = tracks.into();
        let positions = bae_members::Profiles::minted_positions(&self.ids, &tracks);
        self.profiles.insert_playlist_entries(playlist, positions, tracks, place).await
    }

    /// The library's preferences row.
    pub fn preferences(&self) -> &bae_preferences::PreferencesRow {
        &self.preferences
    }

    /// The library's store.
    pub fn store(&self) -> &Store {
        &self.store
    }

    /// The streams a client outside playback reads a track's stored audio
    /// through, as the open library builds them.
    pub fn track_streams(&self) -> bae_track_audio::TrackStreams {
        bae_track_audio::TrackStreams::new(
            std::sync::Arc::new(self.records.clone()),
            self.store.test_sources().files().clone(),
            self.diagnostics.clone(),
        )
    }

    /// The library's records.
    pub fn records(&self) -> &bae_records::Records {
        &self.records
    }

    /// Play the release of `track_id` from that track on `playback`, as a
    /// person playing the track on its album's page does.
    pub async fn play_track(&self, playback: &bae_playback::PlaybackHandle, track_id: &str) {
        let track = self.records.find_track_by_id(track_id).await.unwrap().expect("a held track");
        playback
            .play_release(track.release_id, Some(track_id.to_owned()), false)
            .await
            .expect("the track's release plays");
    }

    /// The library's lists of catalog pictures.
    pub fn cover_lists(&self) -> &bae_records::ReleaseCoverLists {
        &self.cover_lists
    }

    /// The library's people.
    pub fn profiles(&self) -> &bae_members::Profiles {
        &self.profiles
    }

    /// The library's members and admin changes.
    pub fn membership(&self) -> &bae_members::Membership {
        &self.membership
    }

    /// The library's sync status.
    pub fn sync_status(&self) -> &SyncStatus {
        &self.sync_status
    }

    /// The catalog sessions the library asks through.
    pub fn catalogs(&self) -> &CatalogSessions {
        &self.catalogs
    }

    /// The release editor over this library, built as the open library
    /// builds it.
    pub fn release_editor(&self) -> bae_import::ReleaseEditor {
        release_editor_over(
            &self.store,
            &self.records,
            &self.import_tables,
            self.catalogs.clone(),
            &self.diagnostics,
            &self.closing,
        )
    }

    /// Import's tables over the library's store, which the import service
    /// started on it holds.
    pub fn import_tables(&self) -> &bae_import::tables::ImportTables {
        &self.import_tables
    }

    /// The import list's tables over the library's store, which the import
    /// service started on it holds.
    pub fn import_list(&self) -> &bae_import::import_list::ImportList {
        &self.import_list
    }

    /// The token whose cancel ends what runs while the library is open.
    pub fn closing(&self) -> &CancellationToken {
        &self.closing
    }

    /// The clock the library reads.
    pub fn clock(&self) -> &ClockRef {
        &self.clock
    }

    /// The ids the library mints.
    pub fn ids(&self) -> &IdSourceRef {
        &self.ids
    }

    /// The budget of open files the library's holders open the person's
    /// files within.
    pub fn files(&self) -> &coven::FileBudget {
        self.store.test_sources().files()
    }

    /// Where the library reports.
    pub fn diagnostics(&self) -> &Diagnostics {
        &self.diagnostics
    }

    /// The image cache the library fetches covers through.
    pub fn remote_images(&self) -> &RemoteImageCache {
        &self.remote_images
    }

    /// The tile cache the library's viewer zooms pictures from.
    pub fn tiles(&self) -> &bae_local_cache::tiles::PictureTiles {
        &self.tiles
    }

    /// The import service alone, over the library's store, ending as the
    /// library closes.
    #[expect(
        clippy::disallowed_methods,
        reason = "test code: it takes the runtime the test runs on"
    )]
    pub async fn start_import(&self) -> Result<ImportServiceHandle, bae_import::ImportError> {
        bae_import::ImportService::start(
            tokio::runtime::Handle::current(),
            self.store.clone(),
            self.records.clone(),
            self.cover_lists.clone(),
            self.catalogs.clone(),
            self.remote_images.clone(),
            self.diagnostics.clone(),
            self.import_tables.clone(),
            self.import_list.clone(),
            self.clock.clone(),
            self.ids.clone(),
            self.files().clone(),
            std::num::NonZeroUsize::MIN,
            self.closing.child_token(),
        )
        .await
    }

    /// The downloads of people's data alone, asking what the library's
    /// catalog sessions ask, ending as the library closes.
    #[expect(
        clippy::disallowed_methods,
        reason = "test code: it takes the runtime the test runs on"
    )]
    pub async fn start_person_downloads(&self) -> bae_records::PersonDownloads {
        bae_records::PersonDownloads::start(
            self.records.clone(),
            Arc::new(crate::download_sources::LibraryDownloadSources::new(
                self.catalogs.clone(),
                self.profiles.clone(),
            )),
            Arc::new(self.remote_images.clone()),
            self.diagnostics.clone(),
            self.clock.clone(),
            tokio::runtime::Handle::current(),
            self.closing.child_token(),
        )
        .await
        .expect("the downloads start")
    }

    /// [`Self::start_import`] with the Discogs key stored that seeded Discogs
    /// fixtures are asked for with.
    pub async fn start_discogs_import(&self) -> ImportServiceHandle {
        self.catalogs
            .store_discogs_key("test-discogs-token", bae_preferences::DiscogsValidation::Valid)
            .await
            .expect("test Discogs key is stored");
        self.start_import().await.expect("test import service starts")
    }

    /// Import `album_dir` as the already-seeded Discogs release
    /// `release_id_key`, under candidate key `"test"` and a fresh import id,
    /// and return the release id the import landed. Panics if the import
    /// fails.
    pub async fn import_folder(
        &self,
        album_dir: impl Into<std::path::PathBuf>,
        release_id_key: String,
    ) -> String {
        let (release_id, _album_id) = self
            .import_folder_as(
                album_dir.into(),
                release_id_key,
                "test",
                coven::IdSource::new_id(&coven::UuidIds).to_string(),
            )
            .await
            .expect("the test import service accepts and completes the folder import");
        release_id
    }

    /// Send one folder import of `album_dir` as the already-seeded Discogs
    /// release `release_id_key`, under `candidate_key` and `import_id`, and
    /// wait for the worker to finish it, returning (release_id, album_id).
    /// The service is started here and dropped on return — by then the import
    /// has landed everything it writes.
    async fn import_folder_as(
        &self,
        album_dir: std::path::PathBuf,
        release_id_key: String,
        candidate_key: &str,
        import_id: String,
    ) -> Result<(String, String), Box<dyn std::error::Error>> {
        let import = self.start_discogs_import().await;
        import
            .send_command(bae_import::ImportCommand {
                candidate_key: bae_import::CandidateKey::from(candidate_key.as_bytes().to_vec()),
                ..bae_import::test_imports::folder_import(
                    &import_id,
                    album_dir,
                    bae_import::test_imports::discogs_release(release_id_key),
                )
            })
            .await
            .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
        let mut progress_rx = import.subscribe_import(import_id);
        Ok(bae_import::test_imports::wait_for_import_complete(&mut progress_rx).await)
    }

    /// The playback service alone, playing on `device`, timing side-pause
    /// countdowns on `clock` and reporting its position every 100 ms. With
    /// `restore_playback` ("Restore on launch") it resumes the stored queue;
    /// without, the queue and the resume point are forgotten first.
    pub async fn start_playback_on(
        &self,
        device: Box<dyn bae_playback::AudioOutputDevice>,
        clock: bae_playback::PlaybackClockRef,
        restore_playback: bool,
    ) -> bae_playback::PlaybackHandle {
        self.start_playback_reporting(
            self.records.clone(),
            device,
            clock,
            100,
            restore_playback,
            bae_track_audio::data_source::FILL_WINDOW_SIZE,
        )
        .await
    }

    /// [`Self::start_playback_on`] whose readers fetch `fetch_window` bytes at
    /// a time, where the app's fetch
    /// [`FILL_WINDOW_SIZE`](bae_track_audio::data_source::FILL_WINDOW_SIZE):
    /// a test that streams a file larger than a window uses a file a few
    /// windows long, however small.
    pub async fn start_playback_fetching(
        &self,
        device: Box<dyn bae_playback::AudioOutputDevice>,
        clock: bae_playback::PlaybackClockRef,
        restore_playback: bool,
        fetch_window: u64,
    ) -> bae_playback::PlaybackHandle {
        let records = self.records.clone();
        self.start_playback_reporting(records, device, clock, 100, restore_playback, fetch_window)
            .await
    }

    /// [`Self::start_playback_fetching`], restoring playback, whose readers
    /// time by `tries` how they ask storage again for a fetch they lost, so a
    /// test moves those waits apart from playback's own on `clock`.
    pub async fn start_playback_trying_on(
        &self,
        tries: ClockRef,
        device: Box<dyn bae_playback::AudioOutputDevice>,
        clock: bae_playback::PlaybackClockRef,
        fetch_window: u64,
    ) -> bae_playback::PlaybackHandle {
        let store = self.store.under_clock_for_test(tries);
        let records = bae_records::Records::new(store, self.ids.clone());
        self.start_playback_reporting(records, device, clock, 100, true, fetch_window).await
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "test code: it takes the runtime the test runs on"
    )]
    async fn start_playback_reporting(
        &self,
        records: bae_records::Records,
        device: Box<dyn bae_playback::AudioOutputDevice>,
        clock: bae_playback::PlaybackClockRef,
        position_update_interval_ms: u32,
        restore_playback: bool,
        fetch_window: u64,
    ) -> bae_playback::PlaybackHandle {
        self.manager
            .settle_playback_queue(restore_playback)
            .await
            .expect("settle the playback queue");
        bae_playback::PlaybackService::start_with_audio_device_fetching(
            self.store.clone(),
            records,
            self.profiles.clone(),
            self.ids.clone(),
            self.files().clone(),
            bae_playback::tables::PlaybackQueueTables::new(self.store.clone()),
            bae_playback::tables::PlaybackNowRow::new(self.store.clone())
                .await
                .expect("put the playback row"),
            bae_playback::tables::PlaybackTimelineRow::new(self.store.clone())
                .await
                .expect("put the timeline row"),
            self.diagnostics.clone(),
            tokio::runtime::Handle::current(),
            position_update_interval_ms,
            restore_playback,
            device,
            clock,
            bae_preferences::preferences(&self.store)
                .await
                .expect("read the preferences")
                .replay_gain_mode,
            fetch_window,
        )
    }
}

/// The release editor over `store`, built as the open library builds it, on
/// the clock, ids and file budget `store` was built on.
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
pub(crate) fn release_editor_over(
    store: &Store,
    records: &bae_records::Records,
    import_tables: &bae_import::tables::ImportTables,
    catalogs: CatalogSessions,
    diagnostics: &Diagnostics,
    closing: &CancellationToken,
) -> bae_import::ReleaseEditor {
    let sources = store.test_sources();
    crate::assembly::release_editor(
        store,
        records,
        import_tables,
        bae_import::ReleaseReads::new(
            import_tables.clone(),
            catalogs,
            diagnostics.clone(),
            bae_diagnostics::OwnedTasks::new(
                diagnostics.clone(),
                tokio::runtime::Handle::current(),
                tokio_util::sync::CancellationToken::new(),
            ),
        ),
        sources.files(),
        std::num::NonZeroUsize::MIN,
        diagnostics,
        tokio::runtime::Handle::current(),
        sources.clock(),
        sources.ids(),
        closing,
    )
}

/// Open a test library in `dir` under the real clock and real UUID provider.
async fn open_test_db(dir: &std::path::Path) -> Store {
    open_test_db_within(dir, coven::FileBudget::for_test()).await
}

/// [`open_test_db`] opening the person's files within `files`.
async fn open_test_db_within(dir: &std::path::Path, files: coven::FileBudget) -> Store {
    Store::new_test_within(
        crate::SCHEMA,
        dir,
        Arc::new(coven::SystemClock),
        coven::task::HeardBugs::shared(),
        files,
    )
    .await
}

/// Open `dir/test.db` as a library, through the app's own opening step, with
/// `dir` as the library's store dir. Takes the directory rather than making
/// one, so a test that already owns its library directory (a cloned fixture
/// template, a `db/` subdirectory next to an `album/`) uses it too.
pub async fn open_test_library(dir: &std::path::Path) -> TestLibrary {
    open_test_library_with(
        dir,
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await
}

/// [`open_test_library`] asking `providers` — ones routed to a test's own
/// fakes — rather than providers that reach nothing.
pub async fn open_test_library_with(
    dir: &std::path::Path,
    providers: bae_catalogs::providers::Providers,
    http: bae_util::http::Http,
) -> TestLibrary {
    let store = open_test_db(dir).await;
    TestLibrary::open(store, bae_app_dir::AppDir::under_home(dir).unwrap(), providers, http).await
}

/// A library over a store the test created with its own storage and
/// custody, from a builder on `sources`, which the library's services open
/// on as well.
pub async fn test_library_from_handle(
    handle: coven::CovenHandle,
    dir: &std::path::Path,
    providers: bae_catalogs::providers::Providers,
    http: bae_util::http::Http,
    sources: &TestSources,
) -> TestLibrary {
    TestLibrary::open(
        sources.store(handle),
        bae_app_dir::AppDir::under_home(dir).unwrap(),
        providers,
        http,
    )
    .await
}

/// [`open_test_library`] over a fresh temp folder. The returned `TestFolder`
/// owns the database file, so it must outlive the library.
pub async fn setup_test_library() -> (TestLibrary, TestFolder) {
    setup_test_library_with(
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await
}

/// [`setup_test_library`] asking `providers`, ones built over the test's own
/// fakes.
pub async fn setup_test_library_with(
    providers: bae_catalogs::providers::Providers,
    http: bae_util::http::Http,
) -> (TestLibrary, TestFolder) {
    bae_util::test_logs::install();
    let temp_dir = TestFolder::new();
    let library = open_test_library_with(temp_dir.path(), providers, http).await;
    (library, temp_dir)
}

/// [`setup_test_library_with`] with a folder for the album beside it, for a
/// test that writes audio into a folder and imports that folder, whose library
/// and installation open the person's files within `files`, a budget the test
/// sizes and watches. The library's folder, the last of the three, owns the
/// library's files, so it must outlive the library.
pub async fn setup_test_library_with_album_dir_within(
    providers: bae_catalogs::providers::Providers,
    http: bae_util::http::Http,
    files: coven::FileBudget,
) -> (TestLibrary, TestFolder, TestFolder) {
    bae_util::test_logs::install();
    let temp_dir = TestFolder::new();
    let store = open_test_db_within(temp_dir.path(), files).await;
    let library = TestLibrary::open(
        store,
        bae_app_dir::AppDir::under_home(temp_dir.path()).unwrap(),
        providers,
        http,
    )
    .await;
    (library, TestFolder::new(), temp_dir)
}

/// Set up a fresh library through the production creation and open paths.
/// Sync is not set up: tests configure it themselves via
/// connect_*/save_s3_config.
pub fn setup_fresh_library(runtime: &tokio::runtime::Runtime) -> (TestLibrary, TestFolder) {
    let tmp = TestFolder::new();
    let app_dir = bae_app_dir::AppDir::under_home(tmp.path()).unwrap();
    let sources = TestSources::system();
    let installation = sources.installation(app_dir.coven_app_dir());
    let library = runtime.block_on(async {
        let handle = crate::create_library(
            sources.builder(&installation),
            bae_store::EnteredName::parse("Test Library").unwrap(),
            bae_store::EnteredName::parse(bae_store::test_devices::TEST_CREATOR).unwrap(),
            "Test Device",
            &Diagnostics::noop(),
        )
        .await
        .expect("create fresh test store");
        test_library_from_handle(
            handle,
            tmp.path(),
            bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
            bae_util::http::Http::for_test(),
            &sources,
        )
        .await
    });
    (library, tmp)
}

/// A multi-threaded runtime with every driver enabled, for a `#[test]` that has
/// to `block_on` its async work rather than being a `#[tokio::test]` itself —
/// the shape any test that also owns a runtime-driven service needs.
pub fn multi_thread_runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("multi-threaded test runtime")
}

/// The bytes of `release_id`'s stored cover, if it has one.
pub async fn read_cover_image_bytes(library: &TestLibrary, release_id: &str) -> Option<Vec<u8>> {
    library.records().read_cover_image_bytes(release_id, library.files()).await.unwrap()
}

/// What an import landed, beside the library it landed in.
pub struct ImportedRelease {
    pub track_ids: Vec<String>,
    pub release_id: String,
    /// The folder the audio was written into, for a test that reads a real file.
    pub album_dir: TestFolder,
    /// Owns the library's files, so it must outlive the library.
    pub temp_dir: TestFolder,
}

/// Import one Discogs-identified release from a folder, on the calling test's
/// runtime, and return the library beside what it landed: open a fresh
/// library, seed `release` for the fake Discogs endpoint, write the audio with
/// `generate_files`, run the import to completion, and read back the tracks it
/// landed. The arrange every playback test binary starts from.
pub async fn imported_release_setup<G>(
    release: bae_catalogs::discogs::DiscogsRelease,
    candidate_key: &str,
    import_id: String,
    generate_files: G,
) -> Result<(TestLibrary, ImportedRelease), Box<dyn std::error::Error>>
where
    G: FnOnce(&TestFolder),
{
    imported_release_setup_with(
        &bae_catalogs::fake_catalogs::FakeCatalogs::offline(),
        release,
        candidate_key,
        import_id,
        generate_files,
    )
    .await
}

/// [`imported_release_setup`] over a library asking `fakes`, the test's own
/// catalog fakes, which it keeps to seed the releases it imports next.
pub async fn imported_release_setup_with<G>(
    fakes: &bae_catalogs::fake_catalogs::FakeCatalogs,
    release: bae_catalogs::discogs::DiscogsRelease,
    candidate_key: &str,
    import_id: String,
    generate_files: G,
) -> Result<(TestLibrary, ImportedRelease), Box<dyn std::error::Error>>
where
    G: FnOnce(&TestFolder),
{
    imported_release_setup_within(
        fakes,
        coven::FileBudget::for_test(),
        release,
        candidate_key,
        import_id,
        generate_files,
    )
    .await
}

/// [`imported_release_setup_with`] over a library that opens the person's
/// files within `files`, a budget the test sizes and watches.
pub async fn imported_release_setup_within<G>(
    fakes: &bae_catalogs::fake_catalogs::FakeCatalogs,
    files: coven::FileBudget,
    release: bae_catalogs::discogs::DiscogsRelease,
    candidate_key: &str,
    import_id: String,
    generate_files: G,
) -> Result<(TestLibrary, ImportedRelease), Box<dyn std::error::Error>>
where
    G: FnOnce(&TestFolder),
{
    let (library, album_dir, temp_dir) = setup_test_library_with_album_dir_within(
        fakes.providers(),
        bae_util::http::Http::for_test(),
        files,
    )
    .await;

    let release_id_key = fakes.seed_discogs_test_release(release);
    generate_files(&album_dir);

    let (release_id, _album_id) = library
        .import_folder_as(album_dir.path().to_path_buf(), release_id_key, candidate_key, import_id)
        .await?;
    let tracks = library.records().get_tracks_for_release(&release_id).await?;
    let track_ids: Vec<String> = tracks.iter().map(|t| t.id.clone()).collect();

    Ok((library, ImportedRelease { track_ids, release_id, album_dir, temp_dir }))
}
