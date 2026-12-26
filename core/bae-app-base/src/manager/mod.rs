//! The library's operations over its store: what a person does to the
//! library, and the work its transfers, sync and outputs run.
//!
//! `LibraryManager` owns the database handle. Its surface is split into
//! per-entity modules — `release`, `album`, `track`, `artist`, `image`,
//! `export`, `storage`, `sync` — each holding that entity's operations,
//! reading `&Database` / `&CovenHandle` for the covers, pin state and joins
//! an operation needs. It reads none of the library's views: what a screen
//! shows of the library is `bae_views`', which reads the same store.

use bae_diagnostics::{error_kind, ErrorFields, TypedError};
use std::future::Future;
use std::path::PathBuf;
#[cfg(test)]
use std::sync::Arc;

use thiserror::Error;

use bae_diagnostics::{Diagnostics, SyncOperation, TelemetryEvent};
use bae_records::GallerySource;
use bae_records::{CoverCopy, DbFile, NewEmbeddedPreview, NewReleasePreview};
#[cfg(any(test, feature = "test-utils"))]
use bae_records::{DbAlbum, DbPerson, DbRelease, DbTrack};
#[cfg(desktop)]
use bae_records::{NewCover, NewCoverPicture};
use bae_store::Store;
use bae_sync_status::SyncStatus;
use bae_util::task_failure::{Bug, TaskFailed};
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
mod picture_tiles;
mod playback_state;
#[cfg(desktop)]
mod records;
mod release;
pub use device_storage::{DeviceStorage, StorageKind, StoragePart};
mod storage;
mod sync;
use bae_diagnostics::{
    cloud_unlock_category, file_read_category, key_category, storage_error_category,
    storage_setup_category, sync_category,
};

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
    /// An embedded picture a cover pick names is not one of the release's: it
    /// left the release before the pick read it.
    #[error("embedded picture {hash} is not part of release {release_id}")]
    EmbeddedPictureMissing { release_id: String, hash: String },
    /// A release an edit names is not in the library: it was deleted, here
    /// or on another device, before the edit read it, so what the edit acted
    /// on changed meanwhile.
    #[error("release {release_id} is not in the library")]
    ReleaseMissing { release_id: String },
    /// What the person typed failed its invariants (a blank album title, no
    /// album artist, a blank credit name). The editor's typed error, so every
    /// surface reports the same rule rather than its own hand-written sentence.
    #[error(transparent)]
    Edit(#[from] bae_types::edit_validation::EditValidationError),
    #[error("Track mapping error: {0}")]
    TrackMapping(String),
    #[error("Encryption error: {0}")]
    Encryption(#[from] coven::CryptoError),
    #[error("Storage error: {0}")]
    Storage(String),
    /// A picture's tiles could not be cut or read.
    #[error(transparent)]
    Tiles(#[from] bae_local_cache::tiles::TilesError),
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
    /// A person's change to an artist did not commit: the artist is not in
    /// the library as one of its own, a merge named it twice, or the store
    /// failed.
    #[error(transparent)]
    PersonEdit(bae_records::PersonEditError),
    /// The picture picked as an artist's picture or a release's cover cannot
    /// be decoded or resized, or is a file of a type that makes no cover.
    #[error("the picture failed: {detail}")]
    PictureImage { detail: String },
    /// What a person a write fills is filled with could not be fetched: a
    /// source they link could not be reached, or Discogs' picture of them
    /// could not be had. The write wrote nothing.
    #[error(transparent)]
    PersonLookup(bae_catalogs::person_fill::PersonLookupFailed),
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
    /// Deleting bae's files for a removed library, or its removal record,
    /// failed. The record stands until a later deletion completes.
    #[error(transparent)]
    RemovedLibraryFiles(bae_app_dir::AppDirError),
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

impl TypedError for LibraryError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            LibraryError {
                Database,
                Io,
                #[cfg(desktop)]
                Import,
                AlbumMissing,
                FileMissing,
                EmbeddedPictureMissing,
                ReleaseMissing,
                Edit,
                TrackMapping,
                Encryption,
                Storage,
                Tiles,
                FileRead,
                ImageWrite,
                Identity,
                Deletion,
                SetupDismiss,
                AdminChangeDismiss,
                RefusedInviteDismiss,
                PrimaryRelease,
                PersonEdit,
                PictureImage,
                PersonLookup,
                Playback,
                Closed,
                Internal,
                Keyring,
                AppDir,
                RemovedLibraryFiles,
                Preferences,
                StorageAccess,
                StorageSetup,
                CloudUnlock,
                Sync,
                InviteJoining,
                RetryBlockedOperation,
                Validation,
                Cleanup,
            }
        ));
        match self {
            Self::Database(error) => error.record(fields),
            Self::Io(error) => error.record(fields),
            #[cfg(desktop)]
            Self::Import(error) => error.record(fields),
            Self::Edit(error) => error.record(fields),
            Self::Encryption(error) => fields.cause(error),
            Self::Tiles(error) => error.record(fields),
            Self::FileRead { error, .. } => error.record(fields),
            Self::ImageWrite(error) => error.record(fields),
            Self::Identity(refusal) => refusal.record(fields),
            Self::Deletion(error) => error.record(fields),
            Self::SetupDismiss(error) => error.record(fields),
            Self::AdminChangeDismiss(error) => error.record(fields),
            Self::RefusedInviteDismiss(error) => error.record(fields),
            Self::PrimaryRelease(error) => error.record(fields),
            Self::PersonEdit(error) => error.record(fields),
            Self::PersonLookup(error) => error.record(fields),
            Self::Keyring(error) => fields.cause(error),
            Self::AppDir(error) | Self::RemovedLibraryFiles(error) => error.record(fields),
            Self::Preferences(error) => error.record(fields),
            Self::StorageAccess(error) => error.record(fields),
            Self::StorageSetup(error) => fields.cause(error),
            Self::CloudUnlock(error) => fields.cause(error),
            Self::Sync(error) | Self::InviteJoining(error) => error.record(fields),
            Self::RetryBlockedOperation(error) => fields.cause(error.as_ref()),
            Self::Cleanup { operation, .. } => operation.record(fields),
            Self::AlbumMissing { .. }
            | Self::FileMissing { .. }
            | Self::EmbeddedPictureMissing { .. }
            | Self::ReleaseMissing { .. }
            | Self::TrackMapping(_)
            | Self::Storage(_)
            | Self::PictureImage { .. }
            | Self::Playback(_)
            | Self::Closed(_)
            | Self::Internal(_)
            | Self::Validation(_) => {}
        }
    }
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

impl From<bae_records::KeptImageError> for LibraryError {
    fn from(error: bae_records::KeptImageError) -> Self {
        match error {
            bae_records::KeptImageError::Resize(bae_diagnostics::ResizeError::Image { detail }) => {
                Self::PictureImage { detail }
            }
            bae_records::KeptImageError::Resize(bae_diagnostics::ResizeError::Unfinished(
                error,
            )) => error.into(),
            bae_records::KeptImageError::Edit(error) => error.into(),
        }
    }
}

impl From<bae_records::RequestedDeletionError> for LibraryError {
    fn from(error: bae_records::RequestedDeletionError) -> Self {
        use bae_records::RequestedDeletionError as E;
        match error {
            E::AlbumMissing { album_id } => Self::AlbumMissing { album_id },
            E::ReleaseMissing { release_id } => Self::ReleaseMissing { release_id },
            E::Database(error) => Self::Database(error),
            E::Deletion(error) => error.into(),
        }
    }
}

impl From<bae_sync_status::SetupCallError> for LibraryError {
    fn from(error: bae_sync_status::SetupCallError) -> Self {
        use bae_sync_status::SetupCallError as E;
        match error {
            E::Database(error) => Self::Database(error),
            E::Setup(error) => Self::StorageSetup(error),
            E::Sync(error) => Self::Sync(error),
            E::InvalidEndpoint(error) => Self::Validation(format!("invalid S3 endpoint: {error}")),
            E::Unsupported(message) => Self::Internal(message),
        }
    }
}

impl From<bae_members::membership::DeviceError> for LibraryError {
    fn from(error: bae_members::membership::DeviceError) -> Self {
        match error {
            bae_members::membership::DeviceError::Database(error) => Self::Database(error),
            bae_members::membership::DeviceError::Sync(error) => Self::Sync(error),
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
        error.fold(&Self::Database, refused, &|operation, cleanup| Self::Cleanup {
            operation: Box::new(operation),
            cleanup: Box::new(cleanup),
        })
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
            LibraryError::SetupDismiss(error) => error.reported_bug(),
            LibraryError::AdminChangeDismiss(error) => error.reported_bug(),
            LibraryError::RefusedInviteDismiss(error) => error.reported_bug(),
            LibraryError::PrimaryRelease(error) => error.reported_bug(),
            LibraryError::PersonEdit(error) => error.reported_bug(),
            LibraryError::Deletion(error) => error.reported_bug(),
            LibraryError::ImageWrite(error) => error.reported_bug(),
            LibraryError::Sync(error) | LibraryError::InviteJoining(error) => error.reported_bug(),
            LibraryError::Keyring(error) => error.bug(),
            LibraryError::AppDir(error) | LibraryError::RemovedLibraryFiles(error) => error.bug(),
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
            // The file system refused; the same deletion can pass once what
            // stopped it is gone.
            LibraryError::RemovedLibraryFiles(bae_app_dir::AppDirError::Io(_)) => {
                C::Storage(coven::StorageFailure::File)
            }
            LibraryError::RemovedLibraryFiles(error) => error.category(),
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
            | LibraryError::EmbeddedPictureMissing { .. } => C::ChangedMeanwhile,
            LibraryError::Edit(reason) => C::InvalidEdit(*reason),
            LibraryError::ReleaseMissing { .. } => C::ChangedMeanwhile,
            LibraryError::FileRead { error, .. } => file_read_category(error),
            LibraryError::Tiles(error) => tiles_category(error),
            LibraryError::SetupDismiss(error) => setup_dismiss_category(error),
            LibraryError::AdminChangeDismiss(error) => admin_change_dismiss_category(error),
            LibraryError::RefusedInviteDismiss(error) => refused_invite_dismiss_category(error),
            LibraryError::PrimaryRelease(error) => primary_release_category(error),
            LibraryError::PersonEdit(error) => {
                write_error_category(error, person_edit_refusal_category)
            }
            LibraryError::PictureImage { .. } => C::UnreadablePicture,
            LibraryError::PersonLookup(failed) => failed.category(),
            LibraryError::Deletion(error) => write_error_category(error, deletion_refusal_category),
            LibraryError::ImageWrite(error) => {
                write_error_category(error, image_write_refusal_category)
            }
            LibraryError::Identity(bae_records::IdentityRefusal::PersonGone(_)) => {
                C::ChangedMeanwhile
            }
            LibraryError::Cleanup { operation, .. } => operation.category(),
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
fn tiles_category(error: &bae_local_cache::tiles::TilesError) -> bae_diagnostics::UiErrorCategory {
    use bae_local_cache::tiles::TilesError;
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
            error @ bae_records::ImageReadError::CopySize { .. } => {
                Self::Storage(error.to_string())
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

/// What a write's people are filled with could not be had: one person's
/// sources could not give it, or the library could not say who the write
/// creates.
impl From<bae_records::FillFetchError> for LibraryError {
    fn from(error: bae_records::FillFetchError) -> Self {
        match error {
            bae_records::FillFetchError::Person(failed) => Self::PersonLookup(failed),
            bae_records::FillFetchError::Library(error) => error.into(),
        }
    }
}
