//! The open library: every long-lived part of a library, built once as it
//! opens, which the interfaces each take the parts of that they compose, and
//! the order in which the library closes.

#[cfg(desktop)]
use bae_import::IdentificationHandle;
#[cfg(desktop)]
use bae_import::ImportServiceHandle;
use bae_playback::{renderer::CastOutput, PlaybackHandle};
use std::sync::Arc;

use crate::{ClosingStep, LibraryError, LibraryManager, LibraryRemovalError};

/// Every part of an open library, each built once by the composition root.
/// Clones share the parts, and dropping the last clone stops the library's
/// workers as [`OpenLibrary::close`] does.
#[derive(Clone)]
pub struct OpenLibrary {
    parts: Arc<Parts>,
}

struct Parts {
    manager: LibraryManager,
    /// The library's store.
    store: bae_store::Store,
    /// The preferences row, which every setter of a preference writes.
    preferences: bae_preferences::PreferencesRow,
    /// The library's records.
    records: bae_records::Records,
    /// The library's people, profiles and personal collections.
    profiles: bae_members::Profiles,
    /// The library's members and devices.
    membership: bae_members::Membership,
    /// The library's sync status.
    sync_status: bae_sync_status::SyncStatus,
    /// The MCP and Subsonic servers' secrets in this device's keychain.
    secrets: bae_preferences::ServerSecrets,
    /// The installation's budget of open files, which every read of the
    /// library's files takes its places from.
    files: coven::FileBudget,
    /// The source of the ids the library's writes name new rows by.
    ids: coven::IdSourceRef,
    /// Where the library's failures are reported and its blocking work runs.
    diagnostics: bae_diagnostics::Diagnostics,
    /// The streams a client outside playback reads a track's stored audio
    /// through.
    track_streams: bae_track_audio::TrackStreams,
    /// The library's transfers: moves to the cloud, pins, moves to this
    /// device, exports and saves, and the queues' workers.
    transfers: bae_transfers::Transfers,
    /// The library's views.
    views: bae_views::LibraryViews,
    playback: PlaybackHandle,
    /// The cast picker's list, which casting writes and the picker reads.
    cast_picker: bae_playback::renderer::CastPicker,
    /// Casting: the receivers bae finds, and the cast under way with the
    /// session server that serves it.
    cast: Arc<bae_cast::CastController>,
    /// The downloads of the data of the library's people.
    person_downloads: bae_records::PersonDownloads,
    /// The import service, which also owns the identify driver and the
    /// extraction feeding it: one of each per library, reached through it.
    #[cfg(desktop)]
    import: ImportServiceHandle,
    /// Queue-wide identification, started as the library opens: the queue
    /// runs whether or not anyone has the Import section open, and opening a
    /// view is not what starts it.
    #[cfg(desktop)]
    identification: IdentificationHandle,
    /// The editor of the library's releases, and the edits of a release's
    /// metadata and pressing.
    #[cfg(desktop)]
    release_editor: bae_import::ReleaseEditor,
    /// The catalogs import asks, whose Discogs signal writes closing the
    /// library waits for before its store closes.
    #[cfg(desktop)]
    catalogs: bae_import::CatalogSessions,
    /// The library's tile cache, which the viewer's pictures from outside
    /// the library are cut and read through.
    #[cfg(desktop)]
    tiles: bae_local_cache::tiles::PictureTiles,
    /// The providers a person's page asks the catalogs through, at the
    /// servers picked. A phone stores no Discogs key, so it asks Discogs only
    /// at a mirror.
    #[cfg(not(desktop))]
    providers: bae_catalogs::providers::Providers,
    /// Where a person's page fetches the picture a source shows, to keep it.
    remote_images: bae_local_cache::images::RemoteImageCache,
}

impl Drop for Parts {
    /// Stop and join the playback and import worker threads when the last
    /// `OpenLibrary` clone drops. Each runs on its own OS thread and, because
    /// a live command sender is in this very struct, only stops on an
    /// explicit `Shutdown`; nothing else joins them. Until a thread exits it
    /// holds a `LibraryManager` clone, and through the shared coven handle
    /// that pins the store's exclusive open lock — so without joining *every*
    /// such thread the same library can't be reopened in-process. No-ops if
    /// [`OpenLibrary::close`] or a playback `shutdown` already ran: each join
    /// handle is taken once.
    fn drop(&mut self) {
        // Before playback's join, whose thread may be waiting on a receiver.
        self.cast.end_receiver_waits();
        self.person_downloads.stop();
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

impl std::fmt::Debug for OpenLibrary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpenLibrary").field("manager", &self.parts.manager).finish_non_exhaustive()
    }
}

impl OpenLibrary {
    pub(crate) fn new(
        manager: LibraryManager,
        store: bae_store::Store,
        preferences: bae_preferences::PreferencesRow,
        records: bae_records::Records,
        profiles: bae_members::Profiles,
        membership: bae_members::Membership,
        sync_status: bae_sync_status::SyncStatus,
        secrets: bae_preferences::ServerSecrets,
        files: coven::FileBudget,
        ids: coven::IdSourceRef,
        diagnostics: bae_diagnostics::Diagnostics,
        track_streams: bae_track_audio::TrackStreams,
        transfers: bae_transfers::Transfers,
        views: bae_views::LibraryViews,
        playback: PlaybackHandle,
        cast_picker: bae_playback::renderer::CastPicker,
        cast: Arc<bae_cast::CastController>,
        person_downloads: bae_records::PersonDownloads,
        #[cfg(desktop)] import: ImportServiceHandle,
        #[cfg(desktop)] identification: IdentificationHandle,
        #[cfg(desktop)] release_editor: bae_import::ReleaseEditor,
        #[cfg(desktop)] catalogs: bae_import::CatalogSessions,
        #[cfg(desktop)] tiles: bae_local_cache::tiles::PictureTiles,
        #[cfg(not(desktop))] providers: bae_catalogs::providers::Providers,
        remote_images: bae_local_cache::images::RemoteImageCache,
    ) -> Self {
        OpenLibrary {
            parts: Arc::new(Parts {
                manager,
                store,
                preferences,
                records,
                profiles,
                membership,
                sync_status,
                secrets,
                files,
                ids,
                diagnostics,
                track_streams,
                transfers,
                views,
                playback,
                cast_picker,
                cast,
                person_downloads,
                #[cfg(desktop)]
                import,
                #[cfg(desktop)]
                identification,
                #[cfg(desktop)]
                release_editor,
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

    pub fn manager(&self) -> &LibraryManager {
        &self.parts.manager
    }

    pub fn store(&self) -> &bae_store::Store {
        &self.parts.store
    }

    pub fn preferences(&self) -> &bae_preferences::PreferencesRow {
        &self.parts.preferences
    }

    pub fn records(&self) -> &bae_records::Records {
        &self.parts.records
    }

    pub fn profiles(&self) -> &bae_members::Profiles {
        &self.parts.profiles
    }

    pub fn membership(&self) -> &bae_members::Membership {
        &self.parts.membership
    }

    pub fn sync_status(&self) -> &bae_sync_status::SyncStatus {
        &self.parts.sync_status
    }

    pub fn secrets(&self) -> &bae_preferences::ServerSecrets {
        &self.parts.secrets
    }

    pub fn files(&self) -> &coven::FileBudget {
        &self.parts.files
    }

    pub fn ids(&self) -> &coven::IdSourceRef {
        &self.parts.ids
    }

    pub fn diagnostics(&self) -> &bae_diagnostics::Diagnostics {
        &self.parts.diagnostics
    }

    pub fn track_streams(&self) -> &bae_track_audio::TrackStreams {
        &self.parts.track_streams
    }

    pub fn transfers(&self) -> &bae_transfers::Transfers {
        &self.parts.transfers
    }

    pub fn views(&self) -> &bae_views::LibraryViews {
        &self.parts.views
    }

    pub fn playback(&self) -> &PlaybackHandle {
        &self.parts.playback
    }

    pub fn cast_picker(&self) -> &bae_playback::renderer::CastPicker {
        &self.parts.cast_picker
    }

    pub fn person_downloads(&self) -> &bae_records::PersonDownloads {
        &self.parts.person_downloads
    }

    pub fn cast_output(&self) -> Arc<dyn CastOutput> {
        self.parts.cast.clone()
    }

    #[cfg(desktop)]
    pub fn import(&self) -> &ImportServiceHandle {
        &self.parts.import
    }

    #[cfg(desktop)]
    pub fn identification(&self) -> &IdentificationHandle {
        &self.parts.identification
    }

    #[cfg(desktop)]
    pub fn release_editor(&self) -> &bae_import::ReleaseEditor {
        &self.parts.release_editor
    }

    #[cfg(desktop)]
    pub fn catalogs(&self) -> &bae_import::CatalogSessions {
        &self.parts.catalogs
    }

    #[cfg(desktop)]
    pub fn tiles(&self) -> &bae_local_cache::tiles::PictureTiles {
        &self.parts.tiles
    }

    /// The catalogs as a phone asks them now, at the servers picked, with no
    /// Discogs key.
    #[cfg(not(desktop))]
    pub async fn catalog_session(
        &self,
    ) -> Result<bae_catalogs::providers::CatalogSession, bae_store::DbError> {
        crate::download_sources::phone_catalog_session(&self.parts.store, &self.parts.providers)
            .await
    }

    /// The catalog servers the app's build has.
    pub fn build_servers(&self) -> bae_catalogs::servers::BuildServers {
        #[cfg(desktop)]
        {
            self.parts.catalogs.build_servers()
        }
        #[cfg(not(desktop))]
        {
            self.parts.providers.build_servers()
        }
    }

    pub fn remote_images(&self) -> &bae_local_cache::images::RemoteImageCache {
        &self.parts.remote_images
    }

    /// Close the library: stop playback, saving where it was, close casting,
    /// stopping its session server, then stop the identification queue and the
    /// import service, joining each worker, and close the store last. When
    /// this returns no service holds a file of the library, the track it was
    /// playing included, or the store's lock. The order is the one dropping
    /// the last clone keeps; whichever runs first stops each worker, and the
    /// other finds it stopped. A step that panics
    /// is reported as a bug and fails the close, and the steps after it still
    /// run, the store's close among them.
    pub async fn close(&self) -> Result<(), LibraryError> {
        self.close_reporting(&|_| ()).await
    }

    /// [`Self::close`], telling `steps` as each step starts.
    pub async fn close_reporting(
        &self,
        steps: &(dyn Fn(ClosingStep) + Send + Sync),
    ) -> Result<(), LibraryError> {
        let stopped = self.stop_workers(steps).await;
        let closed = self.parts.manager.close_reporting(steps).await;
        match (stopped, closed) {
            (Ok(()), closed) => closed,
            (Err(stopped), Ok(())) => Err(stopped),
            (Err(stopped), Err(closed)) => Err(LibraryError::Cleanup {
                operation: Box::new(stopped),
                cleanup: Box::new(closed),
            }),
        }
    }

    /// Stop the library's workers, leave its store and delete its files,
    /// telling `steps` as each step starts. `coven` is the installation the
    /// library was opened from.
    pub async fn remove(
        &self,
        coven: &coven::Coven,
        steps: &(dyn Fn(ClosingStep) + Send + Sync),
    ) -> Result<(), LibraryRemovalError> {
        self.stop_workers(steps).await.map_err(LibraryRemovalError::Stop)?;
        self.parts.manager.remove_library(coven, steps).await
    }

    /// Stop playback and casting, then identification and import, telling
    /// `steps` as each starts.
    async fn stop_workers(
        &self,
        steps: &(dyn Fn(ClosingStep) + Send + Sync),
    ) -> Result<(), LibraryError> {
        steps(ClosingStep::StoppingPlayback);
        // Before playback's shutdown, which waits behind a receiver that its
        // thread is waiting on.
        self.parts.cast.end_receiver_waits();
        self.parts.playback.shutdown().await;
        // After playback, which ends a cast under way on its receiver.
        self.parts.cast.close().await;
        // Before the store closes: a download ends its write first.
        self.parts.person_downloads.close().await;
        #[cfg(desktop)]
        {
            steps(ClosingStep::StoppingImports);
            let identification = self.parts.identification.clone();
            let import = self.parts.import.clone();
            // Both joins block until their threads exit, so they run off the
            // runtime rather than stall one of its threads.
            self.parts
                .manager
                .blocking("stop identification and import", move || {
                    // Before the import worker's join, as in the drop: a
                    // cancelled candidate writes no row.
                    identification.stop();
                    import.stop_and_join();
                })
                .await?;
            // The import worker waits for the service's work as it exits, and a
            // panicked one does not, so the close waits for it here as well.
            self.parts.import.wait_for_work().await;
            // The calls that make them have stopped; the store is still open.
            self.parts.catalogs.wait_for_writes().await;
        }
        Ok(())
    }
}
