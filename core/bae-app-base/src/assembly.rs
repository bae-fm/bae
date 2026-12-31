//! The library manager's parts, each built once from the library's opened
//! store, and the services that run while the library is open, started once
//! over its store and manager. The bootstrap and every test that opens a
//! library call these, so tests open a library through the app's wiring. The
//! caller opens the store and builds what the manager shares with the
//! library's services: the import's release reads and tables and the closing
//! token. The caller passes them by name.

use crate::download_sources::LibraryDownloadSources;
use crate::{CancellationToken, LibraryError, LibraryManager, OpenLibrary};
use bae_diagnostics::{error_kind, Diagnostics, ErrorFields, TypedError};
use bae_store::{DbError, Store};
use bae_sync_status::SyncStatus;
use coven::{ClockRef, IdSourceRef};

/// Open the library manager over the library's store, with the services it
/// drives built from that store, and the library's transfers, whose workers
/// it starts. `closing` ends their tasks when it is cancelled, and closing
/// the manager waits for them. It waits for `full_disk`'s write too.
pub async fn open_library_manager(
    store: Store,
    #[cfg(desktop)] preferences: bae_preferences::PreferencesRow,
    records: bae_records::Records,
    #[cfg(any(test, feature = "test-utils", debug_assertions))] profiles: bae_members::Profiles,
    sync_status: SyncStatus,
    full_disk: std::sync::Arc<bae_sync_status::FullDiskWriter>,
    closing: CancellationToken,
    app_dir: bae_app_dir::AppDir,
    clock: ClockRef,
    #[cfg(any(test, feature = "test-utils", debug_assertions))] ids: IdSourceRef,
    files: coven::FileBudget,
    diagnostics: Diagnostics,
    runtime_handle: tokio::runtime::Handle,
    tiles: bae_local_cache::tiles::PictureTiles,
    #[cfg(desktop)] remote_images: bae_local_cache::images::RemoteImageCache,
) -> Result<(LibraryManager, bae_transfers::Transfers), DbError> {
    let transfers = bae_transfers::Transfers::open(
        store.clone(),
        #[cfg(desktop)]
        preferences.clone(),
        records.clone(),
        clock.clone(),
        #[cfg(desktop)]
        files.clone(),
        diagnostics.clone(),
        runtime_handle.clone(),
        closing.child_token(),
    )
    .await?;
    let manager = LibraryManager::new(
        store,
        records,
        #[cfg(any(test, feature = "test-utils", debug_assertions))]
        profiles,
        sync_status,
        full_disk,
        app_dir,
        #[cfg(any(test, feature = "test-utils", debug_assertions))]
        clock,
        #[cfg(any(test, feature = "test-utils", debug_assertions))]
        ids,
        files,
        diagnostics,
        runtime_handle,
        tiles,
        #[cfg(desktop)]
        remote_images,
        transfers.clone(),
        closing,
    );
    Ok((manager, transfers))
}

/// Where playback plays.
pub enum PlaybackOutput {
    /// The system's audio output, shared with other apps as `AudioFocus`
    /// says.
    System(bae_playback::AudioFocus),
    /// An output a test supplies: every output the service opens, the main
    /// player's and any preview's, comes from it.
    #[cfg(any(test, feature = "test-utils"))]
    Device(Box<dyn bae_playback::AudioOutputDevice>),
}

/// Start the services that run while the library is open — playback, casting,
/// the downloads of people's data, and on desktop the import service and
/// queue-wide identification — and the
/// one owner of the opened library over them. `restore_playback` ("Restore on
/// launch") keeps the stored queue and resumes its track; off, the queue and
/// the resume point are forgotten before playback starts, so no screen reads
/// a queue the library is about to drop. `playback_clock` is playback's time
/// source for side-pause countdowns.
pub async fn start_library_services(
    manager: LibraryManager,
    transfers: bae_transfers::Transfers,
    store: Store,
    records: bae_records::Records,
    #[cfg(desktop)] cover_lists: bae_records::ReleaseCoverLists,
    profiles: bae_members::Profiles,
    membership: bae_members::Membership,
    sync_status: bae_sync_status::SyncStatus,
    #[cfg(desktop)] catalogs: bae_import::CatalogSessions,
    #[cfg(desktop)] import_tables: bae_import::tables::ImportTables,
    #[cfg(desktop)] import_list: bae_import::import_list::ImportList,
    closing: CancellationToken,
    clock: ClockRef,
    ids: IdSourceRef,
    files: coven::FileBudget,
    diagnostics: Diagnostics,
    runtime_handle: tokio::runtime::Handle,
    remote_images: bae_local_cache::images::RemoteImageCache,
    #[cfg(desktop)] tiles: bae_local_cache::tiles::PictureTiles,
    #[cfg(not(desktop))] providers: bae_catalogs::providers::Providers,
    position_update_interval_ms: u32,
    restore_playback: bool,
    playback_clock: bae_playback::PlaybackClockRef,
    playback_output: PlaybackOutput,
    discovery: bae_cast::renderer::RendererDiscovery,
    device_secrets: coven::Coven,
) -> Result<OpenLibrary, ServicesStartError> {
    let views = bae_views::LibraryViews::new(store.clone());
    let secrets = bae_preferences::ServerSecrets::new(store.clone(), diagnostics.clone());
    let preferences = bae_preferences::PreferencesRow::new(store.clone());
    let opened_files = files.clone();
    let opened_ids = ids.clone();
    let opened_diagnostics = diagnostics.clone();
    let track_streams = bae_track_audio::TrackStreams::new(
        std::sync::Arc::new(records.clone()),
        files.clone(),
        diagnostics.clone(),
    );
    // Every stored name key is of the collation data this build orders names
    // by, before anything lists or writes a name.
    records.settle_name_keys().await?;
    manager.settle_playback_queue(restore_playback).await?;
    let queue_tables = bae_playback::tables::PlaybackQueueTables::new(store.clone());
    // Playback's host rows are put before playback starts and before a screen
    // reads them.
    let now_row = bae_playback::tables::PlaybackNowRow::new(store.clone()).await?;
    let timeline_row = bae_playback::tables::PlaybackTimelineRow::new(store.clone()).await?;
    // No discovery outlives the process that ran it: the cast picker's list
    // starts empty, before anything that writes or reads it can.
    let cast_picker = bae_playback::renderer::CastPicker::new(store.clone());
    cast_picker.clear().await?;
    // Playback plays by the device's loudness setting as it stands now; the
    // setter in the apps' library service carries each change to it.
    let replay_gain_mode = bae_preferences::preferences(&store).await?.replay_gain_mode;
    let playback = match playback_output {
        PlaybackOutput::System(audio_focus) => bae_playback::PlaybackService::start(
            store.clone(),
            records.clone(),
            profiles.clone(),
            ids.clone(),
            files.clone(),
            queue_tables,
            now_row,
            timeline_row,
            diagnostics.clone(),
            runtime_handle.clone(),
            position_update_interval_ms,
            restore_playback,
            playback_clock,
            audio_focus,
            replay_gain_mode,
        ),
        #[cfg(any(test, feature = "test-utils"))]
        PlaybackOutput::Device(device) => bae_playback::PlaybackService::start_with_audio_device(
            store.clone(),
            records.clone(),
            profiles.clone(),
            ids.clone(),
            files.clone(),
            queue_tables,
            now_row,
            timeline_row,
            diagnostics.clone(),
            runtime_handle.clone(),
            position_update_interval_ms,
            restore_playback,
            device,
            playback_clock,
            replay_gain_mode,
        ),
    };
    // The cast controller, whose session server starts with the first cast.
    // Closing the library closes it, and a failure below drops it, which ends
    // what it started.
    let cast = bae_cast::CastController::start(
        playback.clone(),
        cast_picker.clone(),
        store.clone(),
        membership.clone(),
        records.clone(),
        files.clone(),
        track_streams.clone(),
        runtime_handle.clone(),
        discovery,
        ids.clone(),
        device_secrets,
        diagnostics.clone(),
    );
    // The downloads of the data of the people the library's writes queued,
    // which ask what this device's catalogs answer.
    let person_downloads = bae_records::PersonDownloads::start(
        records.clone(),
        std::sync::Arc::new(LibraryDownloadSources::new(
            #[cfg(desktop)]
            catalogs.clone(),
            #[cfg(not(desktop))]
            providers.clone(),
            #[cfg(not(desktop))]
            store.clone(),
            profiles.clone(),
        )),
        std::sync::Arc::new(remote_images.clone()),
        diagnostics.clone(),
        clock.clone(),
        runtime_handle.clone(),
        closing.child_token(),
    )
    .await?;
    // The import pipeline (scanning, transcoding, identify) is desktop-only.
    // Mobile is a sync/playback client, so its open library carries just the
    // library manager and the in-core player.
    #[cfg(desktop)]
    {
        let loudness_parallelism = std::thread::available_parallelism().unwrap_or_else(|error| {
            tracing::warn!(%error, "bae could not read the available parallelism and will measure one track at a time");
            std::num::NonZeroUsize::MIN
        });
        let import = bae_import::ImportService::start(
            runtime_handle.clone(),
            store.clone(),
            records.clone(),
            cover_lists,
            catalogs.clone(),
            remote_images.clone(),
            diagnostics.clone(),
            import_tables.clone(),
            import_list,
            clock.clone(),
            ids.clone(),
            files.clone(),
            loudness_parallelism,
            closing.child_token(),
        )
        .await?;
        let release_editor = release_editor(
            &store,
            &records,
            &import_tables,
            import.release_reads(),
            &files,
            loudness_parallelism,
            &diagnostics,
            runtime_handle,
            &clock,
            &ids,
            &closing,
        );
        // Queue-wide identification runs whether or not anyone has the Import
        // section open: opening a view is not what starts it. Its checks of
        // answers against their pictures wait for the picture reader, which
        // the app registers once the library is open.
        let identification = import.start_identification_queue();
        Ok(OpenLibrary::new(
            manager,
            store,
            preferences,
            records,
            profiles,
            membership,
            sync_status,
            secrets,
            opened_files,
            opened_ids,
            opened_diagnostics,
            track_streams,
            transfers,
            views,
            playback,
            cast_picker,
            cast,
            person_downloads,
            import,
            identification,
            release_editor,
            catalogs,
            tiles,
            remote_images,
        ))
    }
    #[cfg(not(desktop))]
    Ok(OpenLibrary::new(
        manager,
        store,
        preferences,
        records,
        profiles,
        membership,
        sync_status,
        secrets,
        opened_files,
        opened_ids,
        opened_diagnostics,
        track_streams,
        transfers,
        views,
        playback,
        cast_picker,
        cast,
        person_downloads,
        providers,
        remote_images,
    ))
}

/// The editor of the library's releases over its parts, which reads a
/// catalog release through `release_reads`.
#[cfg(desktop)]
pub(crate) fn release_editor(
    store: &Store,
    records: &bae_records::Records,
    import_tables: &bae_import::tables::ImportTables,
    release_reads: bae_import::ReleaseReads,
    files: &coven::FileBudget,
    loudness_parallelism: std::num::NonZeroUsize,
    diagnostics: &Diagnostics,
    runtime_handle: tokio::runtime::Handle,
    clock: &ClockRef,
    ids: &IdSourceRef,
    closing: &CancellationToken,
) -> bae_import::ReleaseEditor {
    bae_import::ReleaseEditor::new(
        store.clone(),
        records.clone(),
        import_tables.clone(),
        release_reads,
        files.clone(),
        loudness_parallelism,
        diagnostics.clone(),
        runtime_handle,
        clock.clone(),
        ids.clone(),
        closing.clone(),
    )
}

/// Why the library's services did not start.
#[derive(Debug, thiserror::Error)]
pub enum ServicesStartError {
    /// Settling the playback queue failed.
    #[error(transparent)]
    Library(#[from] LibraryError),
    /// Settling the name keys or emptying the cast picker's list failed.
    #[error(transparent)]
    Database(#[from] DbError),
    /// The import service did not start.
    #[cfg(desktop)]
    #[error(transparent)]
    Import(#[from] bae_import::ImportError),
}

impl TypedError for ServicesStartError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            ServicesStartError {
                Library,
                Database,
                #[cfg(desktop)]
                Import,
            }
        ));
        match self {
            Self::Library(error) => error.record(fields),
            Self::Database(error) => error.record(fields),
            #[cfg(desktop)]
            Self::Import(error) => error.record(fields),
        }
    }
}

impl ServicesStartError {
    /// The class of the failure the services met.
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        match self {
            Self::Library(error) => error.category(),
            Self::Database(error) => bae_diagnostics::database_category(error),
            #[cfg(desktop)]
            Self::Import(error) => error.category(),
        }
    }
}
