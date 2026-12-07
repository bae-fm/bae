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
#[cfg(desktop)]
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;

use thiserror::Error;

#[cfg(desktop)]
use crate::save::SaveService;
use crate::sync::S3ConfigData;
use bae_diagnostics::{Diagnostics, SyncOperation, TelemetryEvent};
use bae_records::GallerySource;
use bae_records::{
    CoverCopy, DbFile, DbRelease, ImageRef, LibraryImageType, NewEmbeddedPreview, NewReleasePreview,
};
#[cfg(desktop)]
use bae_records::{DbAlbum, DbPerson, DbTrack};
#[cfg(desktop)]
use bae_records::{NewCover, NewCoverPicture};
use bae_store::Store;
use bae_sync_status::SyncStatus;
use bae_types::release_storage::ReleaseStorageAction;
use bae_util::task_failure::{caught, Bug, TaskFailed};
use coven::ClockRef;
use coven::IdSourceRef;

mod service;

mod album;
mod person;
pub use person::credit_name;
mod collections;
mod config;
pub(crate) mod coven_files;
mod device_storage;
#[cfg(desktop)]
mod document;
mod downloads;
#[cfg(any(test, feature = "test-utils", debug_assertions))]
mod fixture;
mod person_fills;
#[cfg(any(test, feature = "test-utils", debug_assertions))]
pub use fixture::{
    FixtureAlbum, FixturePlaying, FixturePlayingAudio, FixturePlayingTrack, FixturePlaylist,
    FixturePlaylistTrack, FixtureTracks, LibraryFixture, LibraryFixtureError,
};
#[cfg(all(any(test, feature = "test-utils", debug_assertions), desktop))]
pub use fixture::{
    FixtureCandidate, FixtureCandidateState, FixtureWatchedFolder, FIXTURE_IMPORT_FAILURE,
    FIXTURE_LOOKUP_FAILURE,
};
/// Desktop-only, under the same predicate as the rest of the export surface (the
/// queue field below, and `crate::save`). Exporting writes a directory tree
/// next to the user's chosen folder — a hidden staging sibling, a marker file, a
/// rename into place — which a sandboxed iOS/Android document URL does not offer,
/// and the preset half of it needs the desktop-only encoder in `crate::save`.
/// Compiling the producers out with the worker is what makes a mobile export call
/// a compile error rather than a release that sits `Queued` with nothing to run it.
#[cfg(desktop)]
mod export;
mod image;
mod lifecycle;
mod locality;
mod members;
#[cfg(desktop)]
mod output;
mod picture_tiles;
mod pin;
mod playback_state;
#[cfg(desktop)]
mod records;
mod release;
#[cfg(desktop)]
mod release_edit;
#[cfg(all(desktop, any(test, feature = "test-utils")))]
mod release_edit_parts;
#[cfg(desktop)]
mod release_metadata;
pub use config::LiveSaveChoice;
pub use device_storage::{DeviceStorage, StorageKind, StoragePart};
pub use members::{DeviceCutOff, DeviceRemoval};
#[cfg(desktop)]
pub use release_edit::{GonePick, LiveReleaseEditPart, LostTrackData};
#[cfg(all(desktop, any(test, feature = "test-utils")))]
pub use release_edit_parts::ReleaseEditParts;
#[cfg(desktop)]
mod save;
#[cfg(desktop)]
pub(crate) use save::SaveWindow;
mod storage;
mod sync;
use bae_diagnostics::{
    cloud_unlock_category, device_only_category, file_read_category, key_category,
    storage_error_category, storage_setup_category, sync_category,
};
pub use sync::{storage_setup_finishing, storage_setup_share, AccessKeyOutcome};
mod track;
mod uploads;
pub use uploads::{UploadBatchFailure, UploadReceipt, UploadReleasesOutcome};

/// What asked for a release: an edit of it (its records, its metadata, its
/// deletion), an export, a save, or a transfer of its files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseWork {
    Edit,
    Export,
    Save,
    Transfer,
}

impl LibraryError {
    /// The refusal of `work` asked of `release_id`, which the library no
    /// longer holds.
    pub fn release_missing(release_id: &str, work: ReleaseWork) -> Self {
        Self::ReleaseMissing { release_id: release_id.to_string(), work }
    }
}

#[derive(Error, Debug)]
pub enum LibraryError {
    #[error("Database error: {0}")]
    Database(#[from] bae_store::DbError),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    /// An import step the library ran failed — reading a catalog release
    /// against a release's tracks, fetching a cover, a candidate's paths —
    /// as the import error itself, so every surface words the refusal it is
    /// (another number of tracks, discs that fit alike) rather than a
    /// generic line.
    #[error(transparent)]
    #[cfg(desktop)]
    Import(Box<bae_import::ImportError>),
    /// An album an operation names is not in the library: it was deleted,
    /// here or on another device, or holds no release, before the operation
    /// read it.
    #[error("album {album_id} is not in the library")]
    AlbumMissing { album_id: String },
    /// A file an operation names is not one of the release's: it left the
    /// release before the operation read it.
    #[error("file {file_id} is not part of release {release_id}")]
    FileMissing { release_id: String, file_id: String },
    /// An edit lays out another number of tracks than the release holds:
    /// tracks came or went after the edit was composed.
    #[error("the release has {release_tracks} tracks, the edit supplies {edit_tracks}")]
    TrackCountChanged { release_tracks: usize, edit_tracks: usize },
    /// A release editor named a track row its form doesn't hold.
    #[error("release edit has no track row '{0}'")]
    EditRowMissing(String),
    /// A release an operation names is not in the library: it was deleted,
    /// here or on another device, before the operation read it. `work` is
    /// what asked for it, whose line the refusal shows under: an edit's
    /// says what it acted on changed meanwhile.
    #[error("release {release_id} is not in the library")]
    ReleaseMissing { release_id: String, work: ReleaseWork },
    /// The file name pattern a save names its files by can't make a name;
    /// nothing was written.
    #[error("the file name pattern can't make a name: {0}")]
    FilenamePattern(bae_preferences::NamePatternError),
    /// The folder name pattern a release save names its folder by can't make
    /// a name; nothing was written.
    #[error("the folder name pattern can't make a name: {0}")]
    FolderPattern(bae_preferences::NamePatternError),
    /// A verbatim release export (reproducing the imported file set) failed.
    #[error("Export error: {0}")]
    Export(String),
    /// A save (rendered output — track or release) failed.
    #[error("Save error: {0}")]
    Save(String),
    /// What the person typed failed its invariants (a blank album title, no
    /// album artist, a blank credit name). The editor's typed error, so every
    /// surface reports the same rule rather than its own hand-written sentence.
    #[error(transparent)]
    Edit(#[from] bae_types::edit_validation::EditValidationError),
    #[error("Release editor cannot load: {0}")]
    #[cfg(desktop)]
    ReleaseEditLoad(#[from] bae_import::ReleaseEditLoadError),
    /// A release editor's save found the release changed since the editor
    /// opened on it, and wrote nothing.
    #[error("Release '{release_id}' changed since its editor opened")]
    ReleaseEditStale { release_id: String },
    /// A release editor's save deletes a track that has a rating, a play in
    /// the history or a playlist entry, and the person has not accepted that
    /// loss; it wrote nothing.
    #[error(
        "Saving release '{release_id}' deletes tracks that have ratings, plays or playlist entries"
    )]
    TrackDataWouldBeLost { release_id: String },
    /// A metadata edit found, in its write, the release changed since the
    /// edit read it, and wrote nothing.
    #[error("Release '{release_id}' changed while it was being edited")]
    ReleaseChangedDuringEdit { release_id: String },
    #[error("Track mapping error: {0}")]
    TrackMapping(String),
    #[error("Encryption error: {0}")]
    Encryption(#[from] coven::CryptoError),
    #[error("Storage error: {0}")]
    Storage(String),
    /// A picture's tiles could not be cut or read.
    #[error(transparent)]
    Tiles(#[from] bae_pictures::tile_cache::TilesError),
    /// Reading, pinning, or unpinning a file's bytes through coven failed.
    #[error("{operation}: {error}")]
    FileRead {
        operation: String,
        #[source]
        error: Box<coven::FileReadError>,
    },
    /// An image's replacement did not commit: another write of the image
    /// landed after it was planned, or the store failed.
    #[error(transparent)]
    ImageWrite(bae_records::ImageWriteError),
    /// A write's credits cannot be written as the library stands.
    #[error(transparent)]
    Identity(bae_records::IdentityRefusal),
    /// A deletion did not commit: what it deletes changed after it was
    /// planned, or the store failed.
    #[error(transparent)]
    Deletion(bae_records::DeletionError),
    /// A write moving a release's files to the cloud did not commit: no
    /// storage is set up, the release is gone or holds no files, coven
    /// refused to move one of its files, or the store failed.
    #[error(transparent)]
    StorageMove(bae_transfers::StorageMoveError),
    /// A dismissal of a storage setup that ended undone did not commit: the
    /// operation is no such setup, or the store failed.
    #[error(transparent)]
    SetupDismiss(bae_sync_status::SetupDismissError),
    /// A dismissal of a finished admin change did not commit: the operation
    /// is no admin change of this device's, or the store failed.
    #[error(transparent)]
    AdminChangeDismiss(bae_members::admin_change::AdminChangeDismissError),
    /// A dismissal of an invite a sharing refusal ended did not commit: the
    /// operation is no such invite's, or the store failed.
    #[error(transparent)]
    RefusedInviteDismiss(bae_members::membership::RefusedInviteDismissError),
    /// Making a release its album's primary did not commit: the release is
    /// not one of the album's, or the store failed.
    #[error(transparent)]
    PrimaryRelease(bae_records::PrimaryReleaseError),
    /// Adding or renaming an artist's other printed name did not commit:
    /// the artist is not in the library, or the store failed.
    #[error(transparent)]
    CreditName(bae_records::CreditNameError),
    /// A person's change to an artist did not commit: the artist is not in
    /// the library as one of its own, a merge named it twice, or the store
    /// failed.
    #[error(transparent)]
    PersonEdit(bae_records::PersonEditError),
    /// The image picked for an artist's picture cannot be decoded or resized.
    #[error("the artist picture failed: {detail}")]
    PictureImage { detail: String },
    /// What a person a write fills is filled with could not be fetched: a
    /// source they link could not be reached, or Discogs' picture of them
    /// could not be had. The write wrote nothing.
    #[error(transparent)]
    PersonLookup(bae_catalogs::person_fill::PersonLookupFailed),
    /// The people a write creates or links are not the people bae fetched
    /// the data of before the write: another write changed them meanwhile.
    #[error("the library's people changed while their data was fetched")]
    PeopleChanged,
    /// Making a release local again failed; coven removed what the call
    /// made, so the release stays in the cloud.
    #[error("make release local: {0}")]
    MoveToThisDevice(#[source] Box<coven::DeviceOnlyError>),
    #[error("Playback error: {0}")]
    Playback(String),
    /// Work asked of a library after it closed; nothing of it started.
    #[error("{0} cannot start: the library is closed")]
    Closed(&'static str),
    /// An internal invariant the caller can't act on (a missing platform driver,
    /// a provider used through the wrong entry point).
    #[error("{0}")]
    Internal(String),
    /// The OS keyring couldn't be read or written (encryption key, storage
    /// credentials, Discogs/MCP tokens).
    #[error("Keyring error: {0}")]
    Keyring(#[from] coven::KeyError),
    /// Reading or writing bae's directory failed: the library list, the
    /// active-library pointer, a removal record.
    #[error("Config error: {0}")]
    AppDir(#[from] bae_app_dir::AppDirError),
    /// Reading or writing this device's preferences failed, or a change to
    /// them was refused.
    #[error("Config error: {0}")]
    Preferences(#[from] bae_preferences::PreferencesError),
    /// Building or probing storage failed — bad credentials/config
    /// (`Configuration`) or an unreachable backend (`Transport`).
    #[error("Storage error: {0}")]
    StorageAccess(#[from] coven::StorageError),
    #[error("Storage setup error: {0}")]
    StorageSetup(#[from] coven::StorageSetupError),
    #[error("Cloud unlock error: {0}")]
    CloudUnlock(#[from] coven::StoreKeyUnlockError),
    /// A sync-manager connection or membership operation failed.
    #[error("Sync error: {0}")]
    Sync(#[from] coven::SyncError),
    /// An invite could no longer be cancelled: approval of its person has
    /// begun, and stopping would leave them half joined, or it has ended.
    #[error("the invite can no longer be cancelled: {0}")]
    InviteJoining(#[source] coven::SyncError),
    /// Handing one blocked sync operation back to the sync loop failed — most
    /// often because it is no longer blocked, so there is nothing to retry.
    #[error("Retry blocked operation error: {0}")]
    RetryBlockedOperation(#[source] Box<coven::OperationError>),
    /// A bae-level input validation failed (an empty library name). bae's own
    /// validation, not coven's — the detail is log-only, so the user sees the
    /// generic settings line.
    #[error("{0}")]
    Validation(String),
    #[error("{operation}; cleanup also failed: {cleanup}")]
    Cleanup { operation: Box<LibraryError>, cleanup: Box<LibraryError> },
}

impl LibraryError {
    pub(crate) fn file_read(operation: impl Into<String>, error: coven::FileReadError) -> Self {
        Self::FileRead { operation: operation.into(), error: Box::new(error) }
    }
}

impl From<bae_records::TrackAudioError> for LibraryError {
    fn from(error: bae_records::TrackAudioError) -> Self {
        match error {
            bae_records::TrackAudioError::Database(error) => Self::Database(error),
            error => Self::TrackMapping(error.to_string()),
        }
    }
}

impl From<bae_members::membership::InviteError> for LibraryError {
    fn from(error: bae_members::membership::InviteError) -> Self {
        use bae_members::membership::InviteError as E;
        match error {
            // A bug of bae's: no path makes a person with no name.
            E::InviterUnnamed => Self::Internal(error.to_string()),
            E::Database(error) => Self::Database(error),
            E::Sync(error) => Self::Sync(error),
        }
    }
}

impl From<coven::DbError> for LibraryError {
    fn from(error: coven::DbError) -> Self {
        Self::Database(error.into())
    }
}

impl From<coven::CovenError> for LibraryError {
    fn from(error: coven::CovenError) -> Self {
        Self::Database(error.into())
    }
}

impl LibraryError {
    /// A write's failure: `refused` words its refusal, and a refused write
    /// whose rollback or byte removal failed too is the refusal with each
    /// failed cleanup after it.
    pub(super) fn of_write<R>(
        error: bae_store::WriteError<R>,
        refused: &impl Fn(R) -> Self,
    ) -> Self {
        use bae_store::WriteError as E;
        match error {
            E::Database(error) => Self::Database(error),
            E::Refused(refusal) => refused(refusal),
            E::Rollback { operation, rollback } => Self::Cleanup {
                operation: Box::new(Self::of_write(*operation, refused)),
                cleanup: Box::new(Self::Database(rollback.into())),
            },
            E::FileCleanup { write, failures } => {
                failures.into_iter().fold(Self::of_write(*write, refused), |operation, failure| {
                    Self::Cleanup {
                        operation: Box::new(operation),
                        cleanup: Box::new(Self::Database(failure.into())),
                    }
                })
            }
        }
    }
}

impl From<bae_records::IdentityWriteError> for LibraryError {
    fn from(error: bae_records::IdentityWriteError) -> Self {
        Self::of_write(error, &Self::Identity)
    }
}

/// A bug a coven call carried back, which its owner reported as it
/// returned, or one coven repeats; whoever meets the failure above shows it
/// and doesn't report it again.
impl bae_util::task_failure::ReportedBug for LibraryError {
    fn reported_bug(&self) -> Option<&coven::task::Bug> {
        use coven::task::CarriesBug;
        match self {
            LibraryError::Database(error) => error.reported_bug(),
            LibraryError::Io(error) => error.reported_bug(),
            LibraryError::Preferences(error) => error.reported_bug(),
            #[cfg(desktop)]
            LibraryError::Import(error) => error.reported_bug(),
            LibraryError::FileRead { error, .. } => error.reported_bug(),
            LibraryError::MoveToThisDevice(error) => error.reported_bug(),
            LibraryError::StorageMove(error) => error.reported_bug(),
            LibraryError::SetupDismiss(error) => error.reported_bug(),
            LibraryError::AdminChangeDismiss(error) => error.reported_bug(),
            LibraryError::RefusedInviteDismiss(error) => error.reported_bug(),
            LibraryError::PrimaryRelease(error) => error.reported_bug(),
            LibraryError::CreditName(error) => error.reported_bug(),
            LibraryError::PersonEdit(error) => error.reported_bug(),
            LibraryError::Deletion(error) => error.reported_bug(),
            LibraryError::ImageWrite(error) => error.reported_bug(),
            LibraryError::Sync(error) | LibraryError::InviteJoining(error) => error.reported_bug(),
            LibraryError::Keyring(error) => error.bug(),
            LibraryError::AppDir(error) => error.bug(),
            LibraryError::StorageAccess(error) => error.bug(),
            LibraryError::StorageSetup(error) => error.bug(),
            LibraryError::CloudUnlock(error) => error.bug(),
            LibraryError::Cleanup { operation, cleanup } => {
                operation.reported_bug().or_else(|| cleanup.reported_bug())
            }
            _ => None,
        }
    }
}

impl LibraryError {
    /// The user-facing diagnostic class the bridge renders. Membership/setup
    /// failures carry the distinctions the cloud-setup and sharing flows show as
    /// different messages (bad credentials vs unreachable backend vs keyring vs
    /// membership); everything else maps to its general class.
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        use bae_diagnostics::UiErrorCategory as C;
        match self {
            LibraryError::Database(error) => bae_diagnostics::database_category(error),
            LibraryError::AppDir(error) => error.category(),
            LibraryError::Preferences(error) => error.category(),
            LibraryError::Validation(_) => C::Config,
            LibraryError::Keyring(error) => key_category(error),
            LibraryError::StorageAccess(e) => storage_error_category(e),
            LibraryError::StorageSetup(error) => storage_setup_category(error),
            LibraryError::CloudUnlock(error) => cloud_unlock_category(error),
            LibraryError::Sync(e) => sync_category(e),
            LibraryError::InviteJoining(_) => C::InviteJoining,
            LibraryError::RetryBlockedOperation(_) => C::Membership,
            #[cfg(desktop)]
            LibraryError::Import(error) => error.category(),
            LibraryError::AlbumMissing { .. }
            | LibraryError::FileMissing { .. }
            | LibraryError::TrackCountChanged { .. } => C::ChangedMeanwhile,
            LibraryError::EditRowMissing(_) => C::Internal,
            LibraryError::Edit(reason) => C::InvalidEdit(*reason),
            LibraryError::ReleaseMissing { work, .. } => match work {
                ReleaseWork::Edit => C::ChangedMeanwhile,
                ReleaseWork::Export => C::Export,
                ReleaseWork::Save => C::Save,
                // A transfer has no line of its own, so its refusal shows
                // the internal one.
                ReleaseWork::Transfer => C::Internal,
            },
            LibraryError::ReleaseEditStale { .. } => C::ReleaseChangedSinceOpened,
            LibraryError::TrackDataWouldBeLost { .. } => C::TrackDataWouldBeLost,
            LibraryError::ReleaseChangedDuringEdit { .. } => C::ChangedMeanwhile,
            LibraryError::FilenamePattern(_) => C::FilenamePatternInvalid,
            LibraryError::FolderPattern(_) => C::FolderPatternInvalid,
            LibraryError::Export(_) => C::Export,
            LibraryError::Save(_) => C::Save,
            LibraryError::FileRead { error, .. } => file_read_category(error),
            LibraryError::Tiles(error) => tiles_category(error),
            LibraryError::MoveToThisDevice(error) => device_only_category(error),
            LibraryError::StorageMove(error) => {
                write_error_category(error, storage_move_refusal_category)
            }
            LibraryError::SetupDismiss(error) => setup_dismiss_category(error),
            LibraryError::AdminChangeDismiss(error) => admin_change_dismiss_category(error),
            LibraryError::RefusedInviteDismiss(error) => refused_invite_dismiss_category(error),
            LibraryError::PrimaryRelease(error) => primary_release_category(error),
            LibraryError::CreditName(error) => credit_name_category(error),
            LibraryError::PersonEdit(error) => {
                write_error_category(error, person_edit_refusal_category)
            }
            LibraryError::PictureImage { .. } => C::Config,
            LibraryError::PersonLookup(failed) => failed.category(),
            LibraryError::PeopleChanged => C::ChangedMeanwhile,
            LibraryError::Deletion(error) => write_error_category(error, deletion_refusal_category),
            LibraryError::ImageWrite(error) => {
                write_error_category(error, image_write_refusal_category)
            }
            LibraryError::Identity(bae_records::IdentityRefusal::PersonGone(_)) => {
                C::ChangedMeanwhile
            }
            LibraryError::Cleanup { operation, .. } => operation.category(),
            #[cfg(desktop)]
            LibraryError::ReleaseEditLoad(_) => C::Internal,
            LibraryError::Io(_)
            | LibraryError::TrackMapping(_)
            | LibraryError::Encryption(_)
            | LibraryError::Storage(_)
            | LibraryError::Playback(_)
            | LibraryError::Closed(_)
            | LibraryError::Internal(_) => C::Internal,
        }
    }
}

/// Work run apart from its caller gave no result: it panicked (a bug the
/// caller has reported), or its runtime is shutting down under it.
/// A catalog session that could not be had failed on the library's own
/// store: its preferences or its keyring.
#[cfg(desktop)]
impl From<bae_import::CatalogSessionError> for LibraryError {
    fn from(error: bae_import::CatalogSessionError) -> Self {
        match error {
            bae_import::CatalogSessionError::Preferences(error) => Self::Database(error),
            bae_import::CatalogSessionError::Keyring(error) => Self::Keyring(error),
        }
    }
}

/// The class a surface words a picture's tile failure in: the opener's own
/// when the original could not be opened, the store's when the cache's rows
/// failed, coven's own when reading the original failed, and otherwise a bug.
fn tiles_category(
    error: &bae_pictures::tile_cache::TilesError,
) -> bae_diagnostics::UiErrorCategory {
    use bae_pictures::tile_cache::TilesError;
    match error {
        TilesError::Open(open) => open.category.clone(),
        TilesError::Shared(error) => tiles_category(error),
        TilesError::Store(error) => bae_diagnostics::database_category(error),
        // A read of the original that failed carries coven's own failure, which
        // says whether it was the network.
        TilesError::Pictures(bae_pictures::PicturesError::Read(error)) => {
            error.get_ref().and_then(|cause| cause.downcast_ref::<coven::FileReadError>()).map_or(
                bae_diagnostics::UiErrorCategory::Internal,
                bae_diagnostics::file_read_category,
            )
        }
        TilesError::Pictures(_)
        | TilesError::Task(_)
        | TilesError::Panicked
        | TilesError::NoTile { .. }
        | TilesError::Missing { .. } => bae_diagnostics::UiErrorCategory::Internal,
    }
}

/// The class a surface words an image replacement's refusal in: when another
/// write of the image beat it, the image changed meanwhile, and the
/// replacement is the person's to make again, over the image that landed.
fn image_write_refusal_category(
    refusal: &bae_records::ImageWriteRefusal,
) -> bae_diagnostics::UiErrorCategory {
    match refusal {
        bae_records::ImageWriteRefusal::Superseded { .. } => {
            bae_diagnostics::UiErrorCategory::ChangedMeanwhile
        }
    }
}

/// An image whose row failed to read is the library's store failure, and
/// one whose file coven could not read is a failed file read.
impl From<bae_records::ImageReadError> for LibraryError {
    fn from(error: bae_records::ImageReadError) -> Self {
        match error {
            bae_records::ImageReadError::Database(error) => Self::Database(error),
            bae_records::ImageReadError::FileRead { operation, error } => {
                Self::FileRead { operation, error }
            }
        }
    }
}

/// An image write that failed in the store is the library's store failure.
impl From<bae_records::ImageWriteError> for LibraryError {
    fn from(error: bae_records::ImageWriteError) -> Self {
        match error {
            bae_store::WriteError::Database(error) => Self::Database(error),
            error => Self::ImageWrite(error),
        }
    }
}

/// The class a surface words a store write's failure in: the store's own by
/// `database_category`, a refusal by `refusal`, and one with a failed rollback
/// or byte removal kept beside it by what failed first.
fn write_error_category<R>(
    error: &bae_store::WriteError<R>,
    refusal: impl Fn(&R) -> bae_diagnostics::UiErrorCategory + Copy,
) -> bae_diagnostics::UiErrorCategory {
    use bae_store::WriteError as E;
    match error {
        E::Refused(reason) => refusal(reason),
        E::Database(error) => bae_diagnostics::database_category(error),
        E::Rollback { operation: failed, .. } | E::FileCleanup { write: failed, .. } => {
            write_error_category(failed, refusal)
        }
    }
}

/// The class a surface words a deletion's failure in: one refused because
/// what it deletes changed meanwhile is the person's to ask for again, as an
/// edit of a release that is gone is.
fn deletion_refusal_category(
    refusal: &bae_records::DeletionRefusal,
) -> bae_diagnostics::UiErrorCategory {
    match refusal {
        bae_records::DeletionRefusal::PlanChanged(_) => {
            bae_diagnostics::UiErrorCategory::ChangedMeanwhile
        }
    }
}

/// A deletion that failed in the store is the library's store failure.
impl From<bae_records::DeletionError> for LibraryError {
    fn from(error: bae_records::DeletionError) -> Self {
        match error {
            bae_store::WriteError::Database(error) => Self::Database(error),
            error => Self::Deletion(error),
        }
    }
}

/// The class a surface words a refused move of a release's files in. No
/// refusal has a line of its own, so each shows the internal one, and the
/// error's detail says why the release did not move.
fn storage_move_refusal_category(
    _refusal: &bae_transfers::StorageMoveRefusal,
) -> bae_diagnostics::UiErrorCategory {
    bae_diagnostics::UiErrorCategory::Internal
}

/// A move's write that failed in the store is the library's store failure.
impl From<bae_transfers::StorageMoveError> for LibraryError {
    fn from(error: bae_transfers::StorageMoveError) -> Self {
        match error {
            bae_store::WriteError::Database(error) => Self::Database(error),
            error => Self::StorageMove(error),
        }
    }
}

/// The class a surface words a refused dismissal of an undone storage setup
/// in: the sync status offers only the setup that ended undone, so another
/// is bae's own fault.
fn setup_dismiss_category(
    error: &bae_sync_status::SetupDismissError,
) -> bae_diagnostics::UiErrorCategory {
    use bae_sync_status::SetupDismissError as E;
    match error {
        E::Database(error) => bae_diagnostics::database_category(error),
        E::NotUndone(_) => bae_diagnostics::UiErrorCategory::Internal,
    }
}

/// A dismissal that failed in the store is the library's store failure.
impl From<bae_sync_status::SetupDismissError> for LibraryError {
    fn from(error: bae_sync_status::SetupDismissError) -> Self {
        match error {
            bae_sync_status::SetupDismissError::Database(error) => Self::Database(error),
            error => Self::SetupDismiss(error),
        }
    }
}

/// The class a surface words a refused dismissal of an admin change in: the
/// list offers only this device's admin changes, so another is bae's own
/// fault.
fn admin_change_dismiss_category(
    error: &bae_members::admin_change::AdminChangeDismissError,
) -> bae_diagnostics::UiErrorCategory {
    use bae_members::admin_change::AdminChangeDismissError as E;
    match error {
        E::Database(error) => bae_diagnostics::database_category(error),
        E::NotAdminChange(_) => bae_diagnostics::UiErrorCategory::Internal,
    }
}

/// The class a surface words a refused dismissal of a refused invite in: the
/// list offers only this device's, so another is bae's own fault.
fn refused_invite_dismiss_category(
    error: &bae_members::membership::RefusedInviteDismissError,
) -> bae_diagnostics::UiErrorCategory {
    use bae_members::membership::RefusedInviteDismissError as E;
    match error {
        E::Database(error) => bae_diagnostics::database_category(error),
        E::NotRefusedInvite(_) => bae_diagnostics::UiErrorCategory::Internal,
    }
}

impl From<bae_members::membership::RefusedInviteDismissError> for LibraryError {
    fn from(error: bae_members::membership::RefusedInviteDismissError) -> Self {
        match error {
            bae_members::membership::RefusedInviteDismissError::Database(error) => {
                Self::Database(error)
            }
            error => Self::RefusedInviteDismiss(error),
        }
    }
}

/// A dismissal that failed in the store is the library's store failure.
impl From<bae_members::admin_change::AdminChangeDismissError> for LibraryError {
    fn from(error: bae_members::admin_change::AdminChangeDismissError) -> Self {
        match error {
            bae_members::admin_change::AdminChangeDismissError::Database(error) => {
                Self::Database(error)
            }
            error => Self::AdminChangeDismiss(error),
        }
    }
}

/// The class a surface words a refused primary release in: a release that
/// moved to another album or left the library after the person picked it
/// is theirs to pick again, from the album as it now stands.
fn primary_release_category(
    error: &bae_records::PrimaryReleaseError,
) -> bae_diagnostics::UiErrorCategory {
    use bae_records::PrimaryReleaseError as E;
    match error {
        E::Database(error) => bae_diagnostics::database_category(error),
        E::NotAlbumRelease { .. } => bae_diagnostics::UiErrorCategory::ChangedMeanwhile,
    }
}

/// Making a release primary that failed in the store is the library's store
/// failure.
impl From<bae_records::PrimaryReleaseError> for LibraryError {
    fn from(error: bae_records::PrimaryReleaseError) -> Self {
        match error {
            bae_records::PrimaryReleaseError::Database(error) => Self::Database(error),
            error => Self::PrimaryRelease(error),
        }
    }
}

/// The class a surface words a refused printed name in: an artist deleted
/// or merged after the person opened it is theirs to find again as the
/// library now holds it.
fn credit_name_category(error: &bae_records::CreditNameError) -> bae_diagnostics::UiErrorCategory {
    use bae_records::CreditNameError as E;
    match error {
        E::Database(error) => bae_diagnostics::database_category(error),
        E::PersonMissing(_) => bae_diagnostics::UiErrorCategory::ChangedMeanwhile,
    }
}

/// A printed name's write that failed in the store is the library's store
/// failure.
impl From<bae_records::CreditNameError> for LibraryError {
    fn from(error: bae_records::CreditNameError) -> Self {
        match error {
            bae_records::CreditNameError::Database(error) => Self::Database(error),
            error => Self::CreditName(error),
        }
    }
}

/// The class a surface words a refused artist change in: an artist deleted
/// or merged after the person opened it is theirs to find again as the
/// library now holds it, as are a catalog that has a record linked, and
/// another name renamed or removed, since the person opened the editor. No
/// screen offers an artist a merge with itself, a blank catalog record, a
/// link that is no web address, a language that is no tag or a bio from no
/// source, so each is a bug.
fn person_edit_refusal_category(
    refusal: &bae_records::PersonEditRefusal,
) -> bae_diagnostics::UiErrorCategory {
    match refusal {
        bae_records::PersonEditRefusal::PersonMissing(_)
        | bae_records::PersonEditRefusal::PictureMissing { .. }
        | bae_records::PersonEditRefusal::CatalogRecordTaken { .. }
        | bae_records::PersonEditRefusal::OtherNameMissing { .. }
        | bae_records::PersonEditRefusal::PeopleChanged => {
            bae_diagnostics::UiErrorCategory::ChangedMeanwhile
        }
        bae_records::PersonEditRefusal::SamePerson(_)
        | bae_records::PersonEditRefusal::BlankCatalogRecord
        | bae_records::PersonEditRefusal::InvalidLink(_)
        | bae_records::PersonEditRefusal::InvalidLanguage(_)
        | bae_records::PersonEditRefusal::BioWithoutSource(_) => {
            bae_diagnostics::UiErrorCategory::Internal
        }
    }
}

/// A person's artist change that failed in the store is the library's store
/// failure.
impl From<bae_records::PersonEditError> for LibraryError {
    fn from(error: bae_records::PersonEditError) -> Self {
        match error {
            bae_store::WriteError::Database(error) => Self::Database(error),
            error => Self::PersonEdit(error),
        }
    }
}

/// A pin's byte counts that make no progress are the store's to explain.
impl From<bae_transfers::DownloadProgressError> for LibraryError {
    fn from(error: bae_transfers::DownloadProgressError) -> Self {
        Self::Storage(error.to_string())
    }
}

impl From<TaskFailed> for LibraryError {
    fn from(failed: TaskFailed) -> Self {
        Self::Internal(failed.to_string())
    }
}

impl From<Bug> for LibraryError {
    fn from(bug: Bug) -> Self {
        Self::Internal(bug.to_string())
    }
}

/// Library operations that run import steps (a release editor's catalog
/// apply, a cover download) report the import error itself; a store failure
/// import met is the library's store failure.
#[cfg(desktop)]
impl From<bae_import::ImportError> for LibraryError {
    fn from(error: bae_import::ImportError) -> Self {
        match error {
            bae_import::ImportError::Database(error) => LibraryError::Database(error),
            other => LibraryError::Import(Box::new(other)),
        }
    }
}

/// Tag fields to embed on an exported track file.
#[cfg(desktop)]
pub struct SaveTags {
    pub title: String,
    /// The track's credits: its own, else the album's. Each is its own
    /// ARTIST value in the file, joined by nothing.
    pub artists: bae_types::credits::CreditLine,
    /// The album's credits, each its own ALBUMARTIST value.
    pub album_artists: bae_types::credits::CreditLine,
    pub album: String,
    /// The year the album first came out.
    pub album_year: Option<i32>,
    /// The year this release came out, else the album's: the file's YEAR.
    pub year: Option<i32>,
    /// The track's medium among its release's, for a release of several
    /// mediums. `None` for a release of one, which writes no disc tag.
    pub disc: Option<u32>,
}

/// Tag data resolved for one track — everything a filename template or the
/// tag writer needs, before applying the user's metadata selection. Resolved
/// from the database alone: no audio or cover read, so the filename-suggestion
/// path can build it without touching a whole file or the cloud.
#[cfg(desktop)]
pub struct ResolvedSaveTags {
    pub tags: SaveTags,
    /// The track's number on its side.
    pub track_number: u32,
    pub total_tracks: usize,
}

#[cfg(desktop)]
impl ResolvedSaveTags {
    /// The tags a saved copy of a track carries, from what the library
    /// stores of it.
    fn of(tags: bae_records::DbTrackTags) -> Self {
        Self {
            tags: SaveTags {
                title: tags.title,
                artists: bae_records::credits::library_line(&tags.artists),
                album_artists: bae_records::credits::library_line(&tags.album_people),
                album: tags.album_title,
                album_year: tags.album_year,
                year: bae_records::shown_year(tags.release_year, tags.album_year),
                disc: tags.disc,
            },
            track_number: tags.number,
            total_tracks: tags.total_tracks,
        }
    }
}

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
    preferences: bae_preferences::PreferencesRow,
    pub(crate) records: bae_records::Records,
    profiles: bae_members::Profiles,
    membership: bae_members::Membership,
    sync_status: SyncStatus,
    /// The app directory this library is registered under: where renaming
    /// another library finds it, where the active-library pointer is written,
    /// and where forgetting this library removes it from.
    app_dir: bae_app_dir::AppDir,
    clock: ClockRef,
    ids: IdSourceRef,
    /// The installation's budget of open files, which every read of the
    /// person's files the manager makes takes its places from.
    pub(crate) files: coven::FileBudget,
    /// Typed telemetry sink, injected at bootstrap alongside the clock/id
    /// sources. The sync-failure path emits through it.
    diagnostics: Diagnostics,
    runtime_handle: tokio::runtime::Handle,
    /// The manager's own background tasks (queue workers, the sync status,
    /// pending subscriptions, startup sync), which each hold a clone of it and
    /// so of the store. [`LibraryManager::close`] ends them all.
    tasks: service::BackgroundTasks,
    /// The "Pin for offline" queue: its table, which the Downloads pane and
    /// the detail views read, and the bytes its active download has moved. A
    /// single serial worker drains it one release at a time. Shared across
    /// manager clones; kept, with its pause, as the library opens (a release
    /// that wasn't fully pinned stays as it was and its entry runs again).
    downloads: bae_transfers::Downloads,
    /// The "Export…" and save queue: its table, which the inspector reads, and
    /// the percent its active output has reached. A single serial worker
    /// drains it one release at a time. Shared across manager clones; emptied
    /// as the library opens. An output changes no release state — it only
    /// reads, and writes to a user directory. Desktop-only: see the `output`
    /// module.
    #[cfg(desktop)]
    outputs: bae_transfers::Outputs,
    /// The tiles of the pictures viewers zoomed, which Clear cache empties.
    tiles: bae_pictures::tile_cache::PictureTiles,
    /// Session cache of provider image responses, keyed by URL. Candidate
    /// preparation and library images own their bytes independently.
    remote_images: bae_catalogs::remote_image::RemoteImageCache,
    /// The catalogs a write that creates people asks what they are filled
    /// with, which import's services ask too.
    #[cfg(desktop)]
    catalogs: bae_import::CatalogSessions,
    /// Where import reads a catalog release, which import's services hold
    /// too.
    #[cfg(desktop)]
    release_reads: bae_import::ReleaseReads,
    /// The import's tables, which read each release editor's draft and
    /// hold the sheet bindings a release's identity is read with.
    #[cfg(desktop)]
    import_tables: bae_import::tables::ImportTables,
    /// Where a test holds each run of a pin's query of which of its
    /// release's files are kept.
    #[cfg(test)]
    pin_reads_hold: Arc<pin::Hold>,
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
#[cfg(test)]
coven::read!(
    UnpinnedFiles(release: String) { unpinned: i64 },
    r#"
    SELECT COUNT(*) AS unpinned
    FROM @bae_records::records::spread_fragments::ReleaseFileRow AS file
    WHERE file.release_id = :release
      AND NOT EXISTS (SELECT 1 FROM coven_pins AS pin WHERE pin.file = file.stored_file)
"#
);

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
