//! The library's operations over its store: what a person does to the
//! library, and the work its transfers, sync and outputs run.
//!
//! `LibraryManager` owns the database handle. Its surface is split into
//! per-entity modules — `release`, `album`, `track`, `artist`, `image`,
//! `export`, `storage`, `sync` — each holding that entity's operations,
//! reading `&Database` / `&CovenHandle` for the covers, pin state and joins
//! an operation needs. It reads none of the library's views: what a screen
//! shows of the library is `bae_views`', which reads the same store.

use std::future::Future;
use std::path::PathBuf;
#[cfg(test)]
use std::sync::Arc;

use bae_diagnostics::{Diagnostics, SyncOperation, TelemetryEvent};
use bae_records::GallerySource;
use bae_records::{CoverCopy, DbFile, NewEmbeddedPreview, NewReleasePreview};
#[cfg(any(test, feature = "test-utils"))]
use bae_records::{DbAlbum, DbPerson, DbRelease, DbTrack};
#[cfg(desktop)]
use bae_records::{NewCover, NewCoverPicture};
use bae_store::Store;
use bae_sync_status::SyncStatus;
use bae_util::task_failure::Bug;
#[cfg(any(test, feature = "test-utils", debug_assertions))]
use coven::ClockRef;
#[cfg(any(test, feature = "test-utils", debug_assertions))]
use coven::IdSourceRef;

mod service;

mod album;
mod config;
pub(crate) mod coven_files;
mod device_storage;
#[cfg(desktop)]
mod document;
mod error;
pub use error::LibraryError;
#[cfg(any(test, feature = "test-utils", debug_assertions))]
mod fixture;
mod person;
#[cfg(any(test, feature = "test-utils", debug_assertions))]
pub use fixture::{
    FixtureAlbum, FixturePlaying, FixturePlayingAudio, FixturePlayingTrack, FixturePlaylist,
    FixtureRelease, FixtureTrackName, FixtureTracks, FixtureWork, LibraryFixture,
    LibraryFixtureError,
};
#[cfg(all(any(test, feature = "test-utils", debug_assertions), desktop))]
pub use fixture::{
    FixtureCandidate, FixtureCandidateState, FixtureWatchedFolder, FIXTURE_IMPORT_FAILURE,
    FIXTURE_LOOKUP_FAILURE,
};
mod image;
mod lifecycle;
mod local_network;
mod picture_tiles;
mod playback_state;
#[cfg(desktop)]
mod records;
mod release;
pub use device_storage::{BeforeResetDeletionWatch, DeviceStorage, StorageKind, StoragePart};
mod storage;
mod sync;

/// Which image to use when changing an album's cover art.
pub enum CoverSelection {
    /// Use an image file already in the library.
    ReleaseImage { file_id: String },
    /// Download a catalog's image from its address, and keep which catalog it
    /// came from.
    RemoteCover { url: String, catalog: bae_catalogs::catalog::Catalog },
    /// Use one of the release's embedded pictures, by the hash of its bytes.
    Embedded { hash: String },
}

/// Persistence and queries for albums, tracks, and files: import state
/// transitions, library browsing, and deletion with cloud-storage cleanup.
#[derive(Clone)]
pub struct LibraryManager {
    store: Store,
    records: bae_records::Records,
    #[cfg(any(test, feature = "test-utils", debug_assertions))]
    profiles: bae_members::Profiles,
    sync_status: SyncStatus,
    /// What writes the row of a full disk, which [`LibraryManager::close`] and
    /// [`LibraryManager::remove_library`] wait for.
    full_disk: std::sync::Arc<bae_sync_status::FullDiskWriter>,
    /// The app directory this library is registered under: where renaming
    /// another library finds it, where the active-library pointer is written,
    /// and where forgetting this library removes it from.
    app_dir: bae_app_dir::AppDir,
    #[cfg(any(test, feature = "test-utils", debug_assertions))]
    clock: ClockRef,
    #[cfg(any(test, feature = "test-utils", debug_assertions))]
    ids: IdSourceRef,
    /// The installation's budget of open files, which every read of the
    /// person's files the manager makes takes its places from.
    files: coven::FileBudget,
    /// Typed telemetry sink, injected at bootstrap alongside the clock/id
    /// sources. The sync-failure path emits through it.
    diagnostics: Diagnostics,
    runtime_handle: tokio::runtime::Handle,
    /// The manager's own background tasks (the sync status, pending
    /// subscriptions, startup sync), which each hold a clone of it and so of
    /// the store. [`LibraryManager::close`] ends them all.
    tasks: bae_diagnostics::OwnedTasks,
    /// The signal that closing the manager sends its tasks, which each
    /// read that ends with the library takes a child of.
    closing: tokio_util::sync::CancellationToken,
    /// The library's transfers, whose download progress the Activity bars
    /// read, and which [`LibraryManager::close`] closes before the store.
    transfers: bae_transfers::Transfers,
    /// The tiles of the pictures viewers zoomed, which Clear cache empties.
    tiles: bae_local_cache::tiles::PictureTiles,
    /// How far the deletion of the data from before a reset has got, which
    /// only [`LibraryManager::delete_data_from_before_reset`] writes.
    before_reset_deletion: tokio::sync::watch::Sender<Option<f64>>,
    /// Session cache of provider image responses, keyed by URL. Candidate
    /// preparation and library images own their bytes independently.
    #[cfg(desktop)]
    remote_images: bae_local_cache::images::RemoteImageCache,
}

impl std::fmt::Debug for LibraryManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LibraryManager").field("store", &self.store).finish_non_exhaustive()
    }
}

// coven's pending records in the order they arose, each with the error
// behind it while this process holds one, for the tests that wait on them.
#[cfg(test)]
coven::read!(
    PendingRecordsInOrder { record: coven::PendingRecord, cause: Option<String> },
    r#"
    SELECT kept.record, kept.cause
    FROM coven_pending AS kept
    ORDER BY kept.position
"#
);

// How many of the release `release`'s files coven lists no pin for.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    UnpinnedFiles(release: String) { unpinned: i64 },
    r#"
    SELECT COUNT(*) AS unpinned
    FROM @bae_records::records::spread_fragments::ReleaseFileRow AS file
    WHERE file.release_id = :release
      AND NOT EXISTS (SELECT 1 FROM coven_pins AS pin WHERE pin.file = file.stored_file)
"#
);

/// Whether coven lists a pin for every file of `release_id`.
#[cfg(any(test, feature = "test-utils"))]
pub async fn all_files_kept(manager: &LibraryManager, release_id: &str) -> bool {
    manager
        .store
        .read_row(UnpinnedFilesParams { release: release_id.into() })
        .await
        .unwrap()
        .unpinned
        == 0
}

// Each release whose storage row's pinned or file count differs from the one
// probed from its files, or that has no storage row, and each whose listing
// row is missing or holds a pinned or file count other than its storage
// row's.
#[cfg(test)]
coven::read!(
    PinDisagreements { disagreement: String },
    r#"
    SELECT release.release_id || ': stored '
               || COALESCE(stored.pinned_count || ' of ' || stored.file_count, 'nothing')
               || ', listed '
               || COALESCE(listed.pinned_count || ' of ' || listed.file_count, 'nothing')
               || ', probed ' || probe.pinned || ' of ' || probe.files AS disagreement
    FROM @bae_records::records::fragments::ReleaseAlbum AS release
    LEFT JOIN @bae_records::release_storage::ReleaseStorageCounts AS stored
        ON stored.release_id = release.release_id
    LEFT JOIN @bae_views::storage::ListedStorageCounts AS listed
        ON listed.release_id = release.release_id
    JOIN (SELECT each.release_id,
                 (SELECT COUNT(*)
                  FROM @bae_records::records::spread_fragments::ReleaseFileRow AS file
                  WHERE file.release_id = each.release_id) AS files,
                 (SELECT COUNT(*)
                  FROM @bae_records::records::spread_fragments::ReleaseFileRow AS file
                  WHERE file.release_id = each.release_id
                    AND EXISTS (SELECT 1 FROM coven_pins AS pin
                                WHERE pin.file = file.stored_file)) AS pinned
          FROM @bae_records::records::fragments::ReleaseAlbum AS each) AS probe
        ON probe.release_id = release.release_id
    WHERE stored.release_id IS NULL OR stored.pinned_count <> probe.pinned
       OR stored.file_count <> probe.files
       OR listed.release_id IS NULL OR listed.pinned_count <> stored.pinned_count
       OR listed.file_count <> stored.file_count
"#
);

// The releases with files whose every file `coven_pins` lists, probed file by
// file.
#[cfg(test)]
coven::read!(
    ProbedPinnedReleases,
    r#"
    SELECT release.release_id
    FROM @bae_records::records::fragments::ReleaseAlbum AS release
    WHERE EXISTS (SELECT 1 FROM @bae_records::records::spread_fragments::ReleaseFileRow AS file
                  WHERE file.release_id = release.release_id)
      AND NOT EXISTS (SELECT 1
                      FROM @bae_records::records::spread_fragments::ReleaseFileRow AS file
                      WHERE file.release_id = release.release_id
                        AND NOT EXISTS (SELECT 1 FROM coven_pins AS pin
                                        WHERE pin.file = file.stored_file))
"#
);

// The release `release`'s storage row: its file count, total size, whether it
// is stored, its pinned and queued counts, and whether its first queued place
// is the first place coven's queue holds for its files.
#[cfg(test)]
coven::read!(
    StorageRowText(release: String) { row: String },
    r#"
    SELECT stored.file_count || ' files, ' || stored.total_size || ' bytes, stored '
               || stored.stored || ', ' || stored.pinned_count || ' pinned, '
               || stored.queued_count || ' queued, '
               || CASE WHEN stored.first_queued_position IS (
                      SELECT MIN(queued.position)
                      FROM @bae_records::records::spread_fragments::ReleaseFileRow AS file
                      JOIN coven_upload_queue AS queued ON queued.file = file.stored_file
                      WHERE file.release_id = stored.release_id)
                  THEN 'first place as queued' ELSE 'first place not as queued' END AS row
    FROM @bae_records::release_storage::ReleaseStorageCounts AS stored
    WHERE stored.release_id = :release
"#
);

// The release `release`'s whole size, and the files its failed move names and
// its move waits for the original of, as its storage row holds them.
#[cfg(test)]
coven::read!(
    StoredSizeAndMove(release: String) { total_size: u64 },
    r#"
    SELECT stored.total_size, stored.failed_move_file, stored.missing_original_file
    FROM @bae_records::release_storage::ReleaseStorageCounts AS stored
    WHERE stored.release_id = :release
"#
);

// How many moves the release `release`'s queued files wait under.
#[cfg(test)]
coven::read!(
    MovesOfRelease(release: String) { moves: i64 },
    r#"
    SELECT COUNT(DISTINCT upload.move) AS moves
    FROM coven_uploads AS upload
    JOIN @bae_records::records::spread_fragments::ReleaseFileRow AS file
        ON file.stored_file = upload.file
    WHERE file.release_id = :release
"#
);

mod held_queues;
#[cfg(test)]
mod listed_releases_tests;
#[cfg(test)]
mod queue_runs_tests;
#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;

/// A release's editor over the library's records, as the open library
/// builds it.
#[cfg(all(desktop, test))]
#[path = "release_edit_tests.rs"]
mod release_edit_tests;

#[cfg(all(desktop, test))]
#[cfg(all(desktop, test))]
#[path = "release_edit_seed_tests.rs"]
mod release_edit_seed_tests;

#[cfg(all(desktop, test))]
#[path = "release_edit_inputs_tests.rs"]
mod release_edit_inputs_tests;

#[cfg(all(desktop, test))]
#[path = "release_edit_album_tests.rs"]
mod release_edit_album_tests;

#[cfg(all(desktop, test))]
#[path = "release_edit_draft_tests.rs"]
mod release_edit_draft_tests;

#[cfg(all(desktop, test))]
#[path = "release_edit_discogs_tests.rs"]
mod release_edit_discogs_tests;

#[cfg(all(desktop, test))]
#[path = "release_metadata_tests.rs"]
mod release_metadata_tests;

#[cfg(test)]
#[path = "track_tests.rs"]
mod track_tests;

#[cfg(test)]
#[path = "uploads_tests.rs"]
mod uploads_tests;

#[cfg(test)]
#[path = "uploads_wait_tests.rs"]
mod uploads_wait_tests;

#[cfg(test)]
#[path = "downloads_tests.rs"]
mod downloads_tests;

#[cfg(test)]
#[path = "downloads_batch_tests.rs"]
mod downloads_batch_tests;

#[cfg(test)]
#[path = "locality_tests.rs"]
mod locality_tests;

#[cfg(all(desktop, test))]
#[path = "output_tests.rs"]
mod output_tests;

#[cfg(test)]
#[path = "pin_transfer_tests.rs"]
mod pin_transfer_tests;

#[cfg(test)]
#[path = "pin_tests.rs"]
mod pin_tests;

#[cfg(test)]
#[path = "pin_progress_tests.rs"]
mod pin_progress_tests;

#[cfg(all(desktop, test))]
#[path = "save_tests.rs"]
mod save_tests;
