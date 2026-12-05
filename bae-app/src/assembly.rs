//! The services that run while a library is open, started once over its
//! opened store and manager. The bootstrap and every test that starts them
//! call this, so tests run the app's wiring.

use crate::AppServices;
use bae_diagnostics::Diagnostics;
#[cfg(desktop)]
use bae_library::CancellationToken;
use bae_library::{LibraryError, LibraryManager};
use bae_store::DbError;
use bae_store::Store;
#[cfg(desktop)]
use coven::ClockRef;
use coven::IdSourceRef;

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

/// Start the services that run while the library is open — playback, and on
/// desktop the import service and queue-wide identification — and the one
/// owner of the opened library over them. `restore_playback` ("Restore on
/// launch") keeps the stored queue and resumes its track; off, the queue and
/// the resume point are forgotten before playback starts, so no screen reads
/// a queue the library is about to drop. `playback_clock` is playback's time
/// source for side-pause countdowns.
pub async fn start_library_services(
    manager: LibraryManager,
    store: Store,
    records: bae_records::Records,
    #[cfg(desktop)] cover_lists: bae_records::ReleaseCoverLists,
    profiles: bae_members::Profiles,
    membership: bae_members::Membership,
    sync_status: bae_sync_status::SyncStatus,
    #[cfg(desktop)] catalogs: bae_import::CatalogSessions,
    #[cfg(desktop)] import_tables: bae_import::tables::ImportTables,
    #[cfg(desktop)] closing: CancellationToken,
    #[cfg(desktop)] clock: ClockRef,
    ids: IdSourceRef,
    files: coven::FileBudget,
    diagnostics: Diagnostics,
    runtime_handle: tokio::runtime::Handle,
    remote_images: bae_catalogs::remote_image::RemoteImageCache,
    #[cfg(desktop)] tiles: bae_pictures::tile_cache::PictureTiles,
    #[cfg(not(desktop))] providers: bae_catalogs::providers::Providers,
    position_update_interval_ms: u32,
    restore_playback: bool,
    playback_clock: bae_playback::PlaybackClockRef,
    playback_output: PlaybackOutput,
) -> Result<AppServices, ServicesStartError> {
    let views = bae_views::LibraryViews::new(store.clone());
    // Every stored name key is of the collation data this build orders names
    // by, before anything lists or writes a name.
    records.settle_name_keys().await?;
    manager.settle_playback_queue(restore_playback).await?;
    let queue_tables = bae_playback::tables::PlaybackQueueTables::new(store.clone());
    let now_row = bae_playback::tables::PlaybackNowRow::new(store.clone());
    let timeline_row = bae_playback::tables::PlaybackTimelineRow::new(store.clone());
    // No discovery outlives the process that ran it: the cast picker's list
    // starts empty, before anything that writes or reads it can.
    let cast_picker = bae_playback::renderer::CastPicker::new(store.clone());
    cast_picker.clear().await?;
    // Playback plays by the device's loudness setting as it stands now; the
    // setter in `AppServices` carries each change to it.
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
    // The import pipeline (scanning, transcoding, identify) is desktop-only.
    // Mobile is a sync/playback client, so its `AppServices` carries just the
    // library manager and the in-core player.
    #[cfg(desktop)]
    {
        let import = bae_import::ImportService::start(
            runtime_handle,
            store.clone(),
            records.clone(),
            cover_lists,
            catalogs.clone(),
            remote_images.clone(),
            profiles.clone(),
            diagnostics,
            import_tables,
            clock,
            ids,
            files,
            closing.child_token(),
        )
        .await?;
        // Queue-wide identification runs whether or not anyone has the Import
        // section open: opening a view is not what starts it.
        let identification = import.start_identification_queue();
        Ok(AppServices::new(
            manager,
            store,
            records,
            profiles,
            membership,
            sync_status,
            views,
            playback,
            cast_picker,
            import,
            identification,
            catalogs,
            tiles,
            remote_images,
        ))
    }
    #[cfg(not(desktop))]
    Ok(AppServices::new(
        manager,
        store,
        records,
        profiles,
        membership,
        sync_status,
        views,
        playback,
        cast_picker,
        providers,
        remote_images,
    ))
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
