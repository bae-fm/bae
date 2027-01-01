//! The typed error the import pipeline threads through every fallible step.
//!
//! Wire-level source errors (`MusicBrainzError`, `DiscogsError`) are kept
//! structurally rather than flattened to a string, so a consumer that needs to
//! tell a MusicBrainz timeout from a malformed payload can read it off the
//! chain. `do_import`, the terminal consumer, is the only place that turns this
//! back into a string, for the user-facing `ImportProgress::Failed { error }`.

use bae_diagnostics::{error_kind, ErrorFields, TypedError};

/// Why an import failed. One class per distinguishable failure the pipeline
/// actually produces.
#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    /// Walking the candidate folder failed (I/O during the tree walk).
    #[error("folder scan failed: {0}")]
    Scan(#[from] crate::folder_scanner::FolderScanError),

    /// The folder is structurally unimportable (damaged audio, no valid
    /// audio). Typed reason reused from the scanner.
    #[error("folder cannot be imported: {0}")]
    InvalidFolder(#[from] crate::folder_scanner::InvalidReason),

    /// A track sheet is bound to audio that holds nothing bae can read.
    #[error("folder cannot be imported: {0}")]
    UnreadableAudio(#[from] crate::folder_scanner::UnreadableAudio),

    /// A catalog could not be asked, or what it answered could not be read.
    #[error(transparent)]
    Catalog(#[from] bae_catalogs::CatalogError),

    /// The release's tracks cannot be laid on the audio by their number:
    /// identification, the shared album and a library re-identify raise this
    /// for any other number than the audio holds, and a person's pick for a
    /// folder only for more.
    #[error("{folder_tracks} tracks in the folder, {release_tracks} on the release")]
    MetadataTrackCount { folder_tracks: u32, release_tracks: u32 },

    /// Several sets of the release's mediums fit the folder's audio equally —
    /// by Disc ID, carrier and lengths — and read as different tracks, so
    /// which of them the folder is a rip of is not known. `sides` names
    /// every side and disc of those sets by its heading on the release, in
    /// release order.
    #[error("the release's {sides:?} fit the folder's audio equally")]
    TiedMediums { sides: Vec<bae_types::mediums::SideHeading> },

    /// Local file-tag evidence can't seed a file-metadata import (no audio files,
    /// a file failed to open / parse, embedded-cover read failure).
    #[error("file tags cannot be read: {detail}")]
    FileTags { detail: String },

    /// A release editor reads the files' tags from the release's audio, and
    /// this device has neither the original of the file `name` nor, as the
    /// computer that keeps the library, the file in the shared copy.
    #[error("{name} is not on this device, so bae can't read its tags")]
    FileNotOnThisDevice { name: String },

    /// coven could not read the release file `name` from where it keeps it:
    /// an open of it, or a read after the open, failed.
    #[error("bae can't read {name}: {error}")]
    FileRead { name: String, error: Box<coven::FileReadError> },

    /// A file the import must read cannot be used: audio that will not decode,
    /// a codec bae can't play, bytes that could not be hashed, or audio a track
    /// named that is no longer in the folder.
    #[error("{detail}")]
    UnusableFile { detail: String },

    /// A document of the folder could not be read, to show the person or to
    /// read what it says about the release: it left the folder, or the disk
    /// refused it.
    #[error("{file} could not be read: {error}")]
    DocumentRead { file: String, error: std::io::Error },

    /// The downloaded or selected cover cannot be parsed, decoded, or resized.
    #[error("cover art failed: {detail}")]
    CoverArt { detail: String },

    /// The selected local cover disappeared or could not be read.
    #[error("cover art failed: {detail}")]
    LocalCover { detail: String },

    /// The import's decode found tracks that would import but not play.
    #[error("decode verification failed for {} track(s): {}", broken.len(), broken.join("; "))]
    DecodeVerification { broken: Vec<String> },

    /// A source file could not be read while the import decoded it (loudness
    /// and decode verification). Carries the read's own error — a missing
    /// file, a full disk, a dropped network volume — and says nothing about
    /// the audio, unlike `DecodeVerification`: importing again once the source
    /// is readable is the remedy.
    #[error("the source audio for {track} could not be read: {error}")]
    SourceRead { track: String, error: bae_audio::sparse_buffer::SourceReadError },

    /// A track's audio is in more files than the app's budget of open files
    /// holds, so the import cannot read the track. The import commits
    /// nothing.
    #[error("the audio of one track is in more files than bae may open at once: {0}")]
    TooManyFilesAtOnce(coven::LeaseTooLarge),

    /// Candidate preparation is immutable from the moment import owns it.
    #[error("This release is being imported and can no longer be edited")]
    CandidateImportInProgress,

    /// A bulk import reached a candidate identification is still answering: a
    /// run is queued for it, running, or writing what it found. The import
    /// would cancel the run and commit what the run is about to replace, so
    /// the candidate is left for the person to import once it is settled.
    #[error("This release is still being identified; import it once identification finishes")]
    CandidateBeingIdentified,

    /// A typed search was started while the library's settings ask no
    /// catalog: each is switched off or lacks its key.
    #[error("no metadata source was available for the search")]
    NoCatalogAsked,

    /// This device already imported a release from these files: one folder
    /// hash is one release on a device (`local_release_origin`). Refused when
    /// the import is asked for, and by the commit when another import of the
    /// same files landed first.
    #[error("this device already imported these files, as release {release_id}")]
    FilesAlreadyImported { release_id: String },

    /// The album the import files its release under was deleted after the
    /// import was prepared, such as when a later write emptied it of its last
    /// release. Nothing was written; the person picks another album, or New
    /// album.
    #[error("the album this import files under was deleted: pick another album or New album")]
    AlbumGone { album_id: String },

    /// A cancel reached an import that is already writing its release, which
    /// is one transaction and completes.
    #[error("This release is already being written to the library and can no longer be cancelled")]
    ImportWriting,

    /// A release read from several folders cannot be worked on as it stands,
    /// or cannot be made: one of its folders changed or is gone, or the files
    /// of the folder they sit in go with another release or are still
    /// downloading.
    #[error("{reason}")]
    GroupingBlocked { reason: crate::grouping::GroupingBlock },

    /// A save of a candidate's whole state was refused.
    #[error(transparent)]
    Preparation(#[from] crate::candidate_standing::PreparationRefusal),

    /// A change to the watched folders, or a write about a folder under one,
    /// was refused.
    #[error(transparent)]
    WatchedFolders(#[from] crate::watched_folder::WatchedFolderRefusal),

    /// Storing a folder's reading was refused.
    #[error(transparent)]
    FolderReading(#[from] crate::grouping::FolderReadingRefusal),

    /// Reading one folder of a watched folder again was refused.
    #[error(transparent)]
    FolderReread(#[from] crate::folder_scan_status::FolderRereadRefusal),

    /// A scan's write was refused: an entry it was to keep as it stood
    /// changed after it was read.
    #[error(transparent)]
    ScanEntryMoved(#[from] crate::folder_scan_status::ScanEntryMoved),

    /// A release of folders picked together could not be read apart again.
    #[error(transparent)]
    Separation(#[from] crate::grouping::SeparationRefusal),

    /// A write about a candidate's state, or the read its run starts from,
    /// was refused.
    #[error(transparent)]
    CandidateState(#[from] crate::candidate_standing::CandidateStateRefusal),

    /// Releases picked to be read as one could not be combined.
    #[error(transparent)]
    Combine(#[from] crate::grouping::CombineRefusal),

    /// The cover chosen names a file or tag artwork the candidate's scan did
    /// not store.
    #[error(transparent)]
    Cover(#[from] crate::CoverRefusal),

    /// The draft or edit does not shape into a savable one (the editor's
    /// typed error).
    #[error(transparent)]
    Edit(#[from] crate::EditValidationError),

    /// A candidate's document could not be opened to read.
    #[error(transparent)]
    Document(#[from] crate::candidate_documents::DocumentRefusal),

    /// A picture of the import list could not be read.
    #[error(transparent)]
    Picture(std::sync::Arc<crate::cover_art::PictureError>),

    /// A change of the artists of a draft's tracks named a row that the draft
    /// lacks, or no track.
    #[error(transparent)]
    TrackEdit(#[from] crate::candidate_standing::TrackEditRefusal),

    /// A release editor's change to a track row was refused.
    #[error(transparent)]
    FormTrack(#[from] crate::types::FormTrackRefusal),

    /// Text typed in a label, barcode or track row that is gone was refused.
    #[error(transparent)]
    TypedRowGone(#[from] crate::types::TypedRowGone),

    /// The release's credits cannot be written as the library stands.
    #[error(transparent)]
    Identity(bae_records::IdentityRefusal),

    /// The candidate changed, or left, between preparing the import and
    /// committing it. Nothing was written; importing again prepares from the
    /// candidate as it now stands.
    #[error(transparent)]
    CandidateMoved(crate::candidate_standing::CandidateMoved),

    /// A candidate's preparation contradicts itself: its draft's author
    /// could not have read it from where it says. No writer here builds one,
    /// so the save that met it wrote nothing.
    #[error("candidate {content_hash}: {contradiction}")]
    Provenance {
        content_hash: String,
        #[source]
        contradiction: crate::ProvenanceContradiction,
    },

    /// A sheet-binding change could not be applied: the candidate, the sheet,
    /// or the audio named is not what it was when the picker offered it. Every
    /// offerable set that crosses to a UI is already filtered to what the sheet
    /// can use, so this is a folder that changed under the choice rather than a
    /// UI that offered something it should not have.
    #[error("that audio can no longer back this sheet: {detail}")]
    SheetBinding { detail: String },

    /// A watched root or a candidate path under one is spelled in a way the
    /// store refuses to key by: relative, climbing out of itself, or not the
    /// one canonical spelling.
    #[error(transparent)]
    WatchedFolder(crate::WatchedPathError),

    /// A folder's OS-level filesystem watch could not be installed or
    /// removed (missing path, permissions). An OS/user condition, not a
    /// broken invariant.
    #[error("folder watch failed: {detail}")]
    Watch { detail: String },

    /// The library's store failed a read or a write import asked of it.
    #[error(transparent)]
    Database(#[from] bae_store::DbError),

    /// An import's write failed, and rolling it back failed too.
    #[error("{operation}; rollback failed: {rollback}")]
    Rollback {
        operation: Box<ImportError>,
        #[source]
        rollback: rusqlite::Error,
    },

    /// An import's write failed, and removing the bytes it staged failed
    /// too, each failure kept.
    #[error("file cleanup failed: {failures:?}; write: {write}")]
    FileCleanup { write: Box<ImportError>, failures: Vec<coven::DbError> },

    /// Where the library syncs to could not be read, which decides where an
    /// import's files go.
    #[error(transparent)]
    Sync(#[from] coven::SyncError),

    /// The session a catalog is asked with could not be had: the library's
    /// preferences or its keyring could not be read.
    #[error(transparent)]
    CatalogSession(#[from] crate::CatalogSessionError),

    /// The Discogs key, or what Discogs said of it, could not be written.
    #[error(transparent)]
    DiscogsKey(Box<crate::DiscogsKeyError>),

    /// The import service stopped, as it does when the library closes,
    /// before the import could be queued: nothing is wrong with the
    /// candidate, and nothing was claimed for it.
    #[error("the import service has stopped")]
    Stopped,

    /// A worker of the import service — the import worker or the folder scan
    /// coordinator — ended on this bug, reported as it happened, before the
    /// command could reach it: the service ended with it. Nothing was
    /// claimed for the candidate.
    #[error("the import service ended on a bug")]
    WorkerFailed(#[source] coven::task::Bug),

    /// A broken invariant, not a user condition: artist-id remap miss,
    /// non-UTF-8 path, work that panicked apart from its caller, missing
    /// library-status row.
    #[error("internal import error: {detail}")]
    Internal { detail: String },
}

impl ImportError {
    /// The store's failure to read the release file `name`: coven's failure
    /// to read its bytes keeps the file's name and reason, and any other is
    /// the library's store failure.
    pub fn of_release_file(name: String, error: bae_store::DbError) -> Self {
        match error {
            bae_store::DbError::FileRead(error) => Self::FileRead { name, error },
            error => Self::Database(error),
        }
    }
}

impl TypedError for ImportError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            ImportError {
                Scan,
                InvalidFolder,
                UnreadableAudio,
                Catalog,
                MetadataTrackCount,
                TiedMediums,
                FileTags,
                FileNotOnThisDevice,
                FileRead,
                UnusableFile,
                DocumentRead,
                CoverArt,
                LocalCover,
                DecodeVerification,
                SourceRead,
                TooManyFilesAtOnce,
                CandidateImportInProgress,
                CandidateBeingIdentified,
                NoCatalogAsked,
                FilesAlreadyImported,
                AlbumGone,
                ImportWriting,
                GroupingBlocked,
                Preparation,
                WatchedFolders,
                FolderReading,
                FolderReread,
                ScanEntryMoved,
                Separation,
                CandidateState,
                Combine,
                Cover,
                Edit,
                Document,
                Picture,
                TrackEdit,
                FormTrack,
                TypedRowGone,
                Identity,
                CandidateMoved,
                Provenance,
                SheetBinding,
                WatchedFolder,
                Watch,
                Database,
                Rollback,
                FileCleanup,
                Sync,
                CatalogSession,
                DiscogsKey,
                Stopped,
                WorkerFailed,
                Internal
            }
        ));
        match self {
            Self::Scan(error) => error.record(fields),
            Self::InvalidFolder(reason) => reason.record(fields),
            Self::UnreadableAudio(error) => error.record(fields),
            Self::Catalog(error) => error.record(fields),
            Self::DocumentRead { error, .. } => error.record(fields),
            Self::FileRead { error, .. } => error.record(fields),
            Self::SourceRead { error, .. } => fields.cause(error.shared()),
            Self::Preparation(refusal) => refusal.record(fields),
            Self::WatchedFolders(refusal) => refusal.record(fields),
            Self::FolderReading(refusal) => refusal.record(fields),
            Self::FolderReread(refusal) => refusal.record(fields),
            Self::ScanEntryMoved(refusal) => refusal.record(fields),
            Self::Separation(refusal) => refusal.record(fields),
            Self::CandidateState(refusal) => refusal.record(fields),
            Self::Combine(refusal) => refusal.record(fields),
            Self::Cover(refusal) => refusal.record(fields),
            Self::Edit(error) => error.record(fields),
            Self::Document(refusal) => refusal.record(fields),
            Self::Picture(error) => error.record(fields),
            Self::TrackEdit(refusal) => refusal.record(fields),
            Self::FormTrack(refusal) => refusal.record(fields),
            Self::TypedRowGone(refusal) => refusal.record(fields),
            Self::Identity(refusal) => refusal.record(fields),
            Self::CandidateMoved(refusal) => refusal.record(fields),
            Self::Provenance { contradiction, .. } => contradiction.record(fields),
            Self::GroupingBlocked { reason } => reason.record(fields),
            Self::WatchedFolder(error) => error.record(fields),
            Self::Database(error) => error.record(fields),
            Self::Rollback { operation, .. } => operation.record(fields),
            Self::FileCleanup { write, .. } => write.record(fields),
            Self::Sync(error) => error.record(fields),
            Self::CatalogSession(error) => error.record(fields),
            Self::DiscogsKey(error) => error.record(fields),
            Self::WorkerFailed(bug) => bug.record(fields),
            Self::MetadataTrackCount { .. }
            | Self::TiedMediums { .. }
            | Self::FileTags { .. }
            | Self::FileNotOnThisDevice { .. }
            | Self::UnusableFile { .. }
            | Self::CoverArt { .. }
            | Self::LocalCover { .. }
            | Self::DecodeVerification { .. }
            | Self::TooManyFilesAtOnce(_)
            | Self::CandidateImportInProgress
            | Self::CandidateBeingIdentified
            | Self::NoCatalogAsked
            | Self::FilesAlreadyImported { .. }
            | Self::AlbumGone { .. }
            | Self::ImportWriting
            | Self::SheetBinding { .. }
            | Self::Watch { .. }
            | Self::Stopped
            | Self::Internal { .. } => {}
        }
    }
}

/// A catalog client's or the image cache's failure is a catalog's failure.
impl From<bae_catalogs::musicbrainz::MusicBrainzError> for ImportError {
    fn from(error: bae_catalogs::musicbrainz::MusicBrainzError) -> Self {
        Self::Catalog(error.into())
    }
}

impl From<bae_catalogs::wikidata::WikidataError> for ImportError {
    fn from(error: bae_catalogs::wikidata::WikidataError) -> Self {
        Self::Catalog(error.into())
    }
}

impl From<bae_catalogs::discogs::client::DiscogsError> for ImportError {
    fn from(error: bae_catalogs::discogs::client::DiscogsError) -> Self {
        Self::Catalog(error.into())
    }
}

impl From<bae_catalogs::remote_image::RemoteImageError> for ImportError {
    fn from(error: bae_catalogs::remote_image::RemoteImageError) -> Self {
        Self::Catalog(error.into())
    }
}

impl From<bae_local_cache::images::ImageCacheError> for ImportError {
    fn from(error: bae_local_cache::images::ImageCacheError) -> Self {
        use bae_local_cache::images::ImageCacheError;
        match error {
            ImageCacheError::Image(error) => error.into(),
            ImageCacheError::Task(failed) => failed.into(),
            ImageCacheError::Store(error) => error.into(),
        }
    }
}

impl From<crate::DiscogsKeyError> for ImportError {
    fn from(error: crate::DiscogsKeyError) -> Self {
        Self::DiscogsKey(Box::new(error))
    }
}

/// Work run apart from its caller gave no result: it panicked (a bug the
/// caller has reported), or its runtime is shutting down under it.
impl From<bae_util::task_failure::TaskFailed> for ImportError {
    fn from(failed: bae_util::task_failure::TaskFailed) -> Self {
        Self::Internal { detail: failed.to_string() }
    }
}

impl ImportError {
    /// The failure a catalog answered with, which is a lookup that failed, or
    /// `None` for an error bae met on its own side — a request it could not
    /// build, an answer it could not parse, a store read.
    pub fn provider_failure(&self) -> Option<bae_catalogs::LookupFailure> {
        match self {
            Self::Catalog(error) => bae_catalogs::search::provider_failure(error),
            _ => None,
        }
    }

    /// Why a step that asked a catalog did not answer: what a provider
    /// answered with, or what bae met on its own side, logged as it is named.
    pub fn failure(&self, what: &str) -> bae_catalogs::Failure {
        bae_catalogs::search::lookup_or_internal(self.provider_failure(), what, self)
    }
}

impl ImportError {
    /// The refusal `refusal` of the catalog release `release` as the
    /// import's error. A tie names every side and disc of the tied mediums by
    /// its heading on `release`, which `records` gives through the library's
    /// placement statement, so the error names them as a stored release's
    /// tracklist would.
    pub async fn of_reading_refusal(
        records: &bae_records::Records,
        release: &bae_catalogs::source_release::SourceRelease,
        refusal: bae_catalogs::reading::ReadingRefusal,
    ) -> Self {
        use bae_catalogs::reading::ReadingRefusal as R;
        match refusal {
            R::TrackCount { folder, release } => {
                Self::MetadataTrackCount { folder_tracks: folder, release_tracks: release }
            }
            R::Tied { mediums } => {
                match records.side_headings(release.held_mediums(), mediums).await {
                    Ok(sides) => Self::TiedMediums { sides },
                    Err(error) => Self::Database(error),
                }
            }
            R::Unreadable { catalog, detail } => {
                bae_catalogs::CatalogError::SourceData { catalog, detail }.into()
            }
        }
    }
}

/// An import's write to the library's records failed: credits or labels
/// that cannot be written, or the store.
impl From<bae_records::IdentityWriteError> for ImportError {
    fn from(error: bae_records::IdentityWriteError) -> Self {
        use bae_store::WriteError as E;
        match error {
            E::Refused(refusal) => Self::Identity(refusal),
            E::Database(error) => Self::Database(error),
            E::Rollback { operation, rollback } => {
                Self::Rollback { operation: Box::new((*operation).into()), rollback }
            }
            E::FileCleanup { write, failures } => {
                Self::FileCleanup { write: Box::new((*write).into()), failures }
            }
        }
    }
}

/// An import's commit failed: its write failed, the library's artists changed
/// under it, or another import of the same files landed first.
impl From<bae_store::WriteError<crate::candidate_standing::ImportCommitRefusal>> for ImportError {
    fn from(error: bae_store::WriteError<crate::candidate_standing::ImportCommitRefusal>) -> Self {
        use crate::candidate_standing::ImportCommitRefusal as R;
        use bae_store::WriteError as E;
        match error {
            E::Refused(R::Write(refusal)) => Self::Identity(refusal),
            E::Refused(R::FilesAlreadyImported { release_id }) => {
                Self::FilesAlreadyImported { release_id }
            }
            E::Refused(R::AlbumGone { album_id }) => Self::AlbumGone { album_id },
            E::Refused(R::CandidateMoved(moved)) => Self::CandidateMoved(moved),
            E::Database(error) => Self::Database(error),
            E::Rollback { operation, rollback } => {
                Self::Rollback { operation: Box::new((*operation).into()), rollback }
            }
            E::FileCleanup { write, failures } => {
                Self::FileCleanup { write: Box::new((*write).into()), failures }
            }
        }
    }
}

/// A scan's write failed: an entry it was to keep changed after it was read,
/// or the store failed.
impl From<bae_store::WriteError<crate::folder_scan_status::ScanEntryMoved>> for ImportError {
    fn from(error: bae_store::WriteError<crate::folder_scan_status::ScanEntryMoved>) -> Self {
        use bae_store::WriteError as E;
        match error {
            E::Refused(moved) => Self::ScanEntryMoved(moved),
            E::Database(error) => Self::Database(error),
            E::Rollback { operation, rollback } => {
                Self::Rollback { operation: Box::new((*operation).into()), rollback }
            }
            E::FileCleanup { write, failures } => {
                Self::FileCleanup { write: Box::new((*write).into()), failures }
            }
        }
    }
}

/// A bug a coven call import made carried back, which the store reported as
/// it returned, one coven repeats, or the bug an import worker ended on,
/// which its thread reported as it happened.
impl bae_util::task_failure::ReportedBug for ImportError {
    fn reported_bug(&self) -> Option<&coven::task::Bug> {
        match self {
            Self::Database(error)
            | Self::CatalogSession(crate::CatalogSessionError::Preferences(error)) => {
                error.reported_bug()
            }
            Self::Sync(error) => error.reported_bug(),
            Self::FileRead { error, .. } => error.reported_bug(),
            Self::WorkerFailed(bug) => Some(bug),
            Self::Rollback { operation, .. } => operation.reported_bug(),
            Self::FileCleanup { write, failures } => write.reported_bug().or_else(|| {
                failures.iter().find_map(bae_util::task_failure::ReportedBug::reported_bug)
            }),
            _ => None,
        }
    }
}

/// A worker of the service that ended before a command reached it: one
/// that returned was stopped as the library closed, and one that panicked
/// ended the service on its bug.
impl From<bae_util::worker_thread::WorkerEnd> for ImportError {
    fn from(end: bae_util::worker_thread::WorkerEnd) -> Self {
        match end {
            bae_util::worker_thread::WorkerEnd::Returned => Self::Stopped,
            bae_util::worker_thread::WorkerEnd::Panicked(bug) => Self::WorkerFailed(bug),
        }
    }
}

/// A store failure an import's read or write met is the library's store
/// failure.
impl From<coven::DbError> for ImportError {
    fn from(error: coven::DbError) -> Self {
        Self::Database(error.into())
    }
}

impl From<rusqlite::Error> for ImportError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Database(error.into())
    }
}

/// A bug a coven call import made carries back: the store's, through the
/// failure that holds it.
impl coven::task::CarriesBug for ImportError {
    fn bug(&self) -> Option<&coven::task::Bug> {
        use coven::task::CarriesBug;
        match self {
            Self::Database(error)
            | Self::CatalogSession(crate::CatalogSessionError::Preferences(error)) => error.bug(),
            Self::Sync(error) => error.bug(),
            Self::FileRead { error, .. } => error.bug(),
            Self::Rollback { operation, .. } => operation.bug(),
            Self::FileCleanup { write, failures } => {
                write.bug().or_else(|| failures.iter().find_map(CarriesBug::bug))
            }
            _ => None,
        }
    }
}

/// A failed rollback or byte removal is kept beside the failure it followed:
/// a store failure keeps it in its own, any other failure stays what it is.
impl coven::WriteFailure for ImportError {
    fn with_rollback(self, rollback: rusqlite::Error) -> Self {
        match self {
            Self::Database(error) => {
                Self::Database(coven::WriteFailure::with_rollback(error, rollback))
            }
            operation => Self::Rollback { operation: Box::new(operation), rollback },
        }
    }

    fn with_cleanup(write: Self, failures: Vec<coven::DbError>) -> Self {
        match write {
            Self::Database(error) => {
                Self::Database(coven::WriteFailure::with_cleanup(error, failures))
            }
            write => Self::FileCleanup { write: Box::new(write), failures },
        }
    }
}

impl ImportError {
    /// This failure as a surface states it: its class, which the surface
    /// words in the person's language, and its own text as the untranslated
    /// detail.
    pub fn ui_error(&self) -> bae_diagnostics::UiError {
        bae_diagnostics::UiError::of(self.category(), self)
    }

    /// The class a surface words this failure in. Expected refusals and
    /// provider failures are kept apart from unusable source data and
    /// internal faults, and every variant chooses its class, so a new failure
    /// has to say how it is shown.
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        use bae_diagnostics::UiErrorCategory as C;
        match self {
            Self::GroupingBlocked { reason } => reason.category(),
            Self::CandidateMoved(_) => C::Import,
            // What the person opened left, or the pane offered what it holds
            // no such thing of, which is bae's own fault.
            Self::Document(refusal) => match refusal {
                crate::candidate_documents::DocumentRefusal::CandidateGone(_)
                | crate::candidate_documents::DocumentRefusal::FileGone { .. } => {
                    C::ChangedMeanwhile
                }
                crate::candidate_documents::DocumentRefusal::NotADocument(_) => C::Internal,
            },
            // The picture's file or candidate left after the screen asked; a
            // failed read or decode is the file's own.
            Self::Picture(error) => match **error {
                crate::cover_art::PictureError::NotInImport(_)
                | crate::cover_art::PictureError::ChangedSinceScan(_)
                | crate::cover_art::PictureError::NoArt(_) => C::ChangedMeanwhile,
                crate::cover_art::PictureError::Open { .. }
                | crate::cover_art::PictureError::ModifiedTime(_)
                | crate::cover_art::PictureError::Pictures(_) => C::Import,
                crate::cover_art::PictureError::Task(_)
                | crate::cover_art::PictureError::Db(_)
                | crate::cover_art::PictureError::CopySize { .. } => C::Internal,
            },
            // Another write took the row before the change of its artists
            // arrived.
            Self::TrackEdit(crate::candidate_standing::TrackEditRefusal::NotARow(_))
            | Self::FormTrack(crate::types::FormTrackRefusal::NotARow(_)) => C::ChangedMeanwhile,
            Self::TrackEdit(crate::candidate_standing::TrackEditRefusal::NoTrackNamed)
            | Self::FormTrack(crate::types::FormTrackRefusal::ArtistsOfAddedRow(_)) => C::Internal,
            Self::TypedRowGone(_) => C::TypedRowGone,
            Self::Edit(reason) => C::InvalidEdit(*reason),
            // Each names what the folder held when it was offered and no
            // longer holds.
            Self::Cover(_) | Self::SheetBinding { .. } => C::ChangedMeanwhile,
            Self::Identity(bae_records::IdentityRefusal::PersonGone(_)) => C::ChangedMeanwhile,
            Self::Database(error) => bae_diagnostics::database_category(error),
            Self::CatalogSession(crate::CatalogSessionError::Preferences(error)) => {
                bae_diagnostics::database_category(error)
            }
            Self::CatalogSession(crate::CatalogSessionError::Keyring(error)) => {
                bae_diagnostics::key_category(error)
            }
            Self::Sync(error) => bae_diagnostics::sync_category(error),
            // A file of the person's that moved, changed or is on another
            // device is theirs to put right, as one whose tags can't be read
            // is. The store words any other failed read.
            Self::FileRead { error, .. } => match **error {
                coven::FileReadError::UserFileMissing { .. }
                | coven::FileReadError::UserFileChanged { .. }
                | coven::FileReadError::DeviceOnly { .. } => C::Import,
                _ => bae_diagnostics::file_read_category(error),
            },
            // What failed first is what the person can act on; the failed
            // rollback or byte removal rides in the detail.
            Self::Rollback { operation: failed, .. } | Self::FileCleanup { write: failed, .. } => {
                failed.category()
            }
            // A cancel that came too late: the import moved on from it.
            Self::ImportWriting => C::ChangedMeanwhile,
            Self::CandidateImportInProgress => C::CandidateImportInProgress,
            Self::CandidateBeingIdentified => C::CandidateBeingIdentified,
            Self::NoCatalogAsked => C::NoCatalogAsked,
            Self::FilesAlreadyImported { .. } => C::FilesAlreadyImported,
            Self::AlbumGone { .. } => C::AlbumGone,
            Self::MetadataTrackCount { folder_tracks, release_tracks } => C::MetadataTrackCount {
                folder_tracks: *folder_tracks,
                release_tracks: *release_tracks,
            },
            Self::TiedMediums { sides } => C::TiedMediums { sides: sides.clone() },
            Self::CoverArt { .. } => C::ImportData,
            Self::Catalog(error) => error.category(),
            Self::Internal { .. } => C::Internal,
            Self::Stopped | Self::WorkerFailed(_) | Self::Provenance { .. } => C::Internal,
            // A candidate that left, was imported, or changed under the
            // save is the person's to work on as it now stands; a save
            // handed what no caller builds is bae's own fault.
            Self::Preparation(refusal) => match refusal {
                crate::candidate_standing::PreparationRefusal::NoState(_)
                | crate::candidate_standing::PreparationRefusal::Imported(_)
                | crate::candidate_standing::PreparationRefusal::TagsChanged(_)
                | crate::candidate_standing::PreparationRefusal::Changed(_) => C::ChangedMeanwhile,
                crate::candidate_standing::PreparationRefusal::DuplicateScanKeys
                | crate::candidate_standing::PreparationRefusal::DraftNotOverAudio(_)
                | crate::candidate_standing::PreparationRefusal::SnapshotOfUnscanned => C::Internal,
            },
            // The watched folders changed under the request; a folder that
            // overlaps one has its own line; a removal naming no folder is
            // bae's own fault.
            Self::WatchedFolders(refusal) => match refusal {
                crate::watched_folder::WatchedFolderRefusal::NoneToRemove => C::Internal,
                crate::watched_folder::WatchedFolderRefusal::Overlap { .. }
                | crate::watched_folder::WatchedFolderRefusal::ParentWatched { .. } => {
                    C::WatchedFolderOverlap
                }
                crate::watched_folder::WatchedFolderRefusal::Unwatched(_)
                | crate::watched_folder::WatchedFolderRefusal::NotWatched(_)
                | crate::watched_folder::WatchedFolderRefusal::InsideChanged { .. } => {
                    C::ChangedMeanwhile
                }
            },
            // The watched folders or the folder's grouping changed after the
            // reading was taken; a reading of another watched folder's
            // folder is bae's own fault.
            Self::FolderReading(refusal) => match refusal {
                crate::grouping::FolderReadingRefusal::WatchedElsewhere { .. }
                | crate::grouping::FolderReadingRefusal::GroupedElsewhere { .. } => {
                    C::ChangedMeanwhile
                }
                crate::grouping::FolderReadingRefusal::OtherRoot { .. } => C::Internal,
            },
            // The watched folder was removed, or read again, under the
            // reading; a reading the walk could not have handed over is
            // bae's own fault.
            Self::FolderReread(refusal) => match refusal {
                crate::folder_scan_status::FolderRereadRefusal::NeverRead(_)
                | crate::folder_scan_status::FolderRereadRefusal::RootMoved(_) => {
                    C::ChangedMeanwhile
                }
                crate::folder_scan_status::FolderRereadRefusal::NotBelow { .. }
                | crate::folder_scan_status::FolderRereadRefusal::DecisionOutside { .. }
                | crate::folder_scan_status::FolderRereadRefusal::EntryOutside { .. } => {
                    C::Internal
                }
            },
            // A pass's write that found an entry changed under it is read
            // again by the pass; one that reaches the person changed
            // meanwhile.
            Self::ScanEntryMoved(_) => C::ChangedMeanwhile,
            // The import pane combines only what it lists, at least two, so
            // a short pick or one that made nothing is bae's own fault; a
            // release that moved or was taken meanwhile is the person's to
            // pick again.
            Self::Combine(refusal) => match refusal {
                crate::grouping::CombineRefusal::TooFewFolders
                | crate::grouping::CombineRefusal::BuiltNothing(_) => C::Internal,
                crate::grouping::CombineRefusal::AlreadyPresent
                | crate::grouping::CombineRefusal::MemberChanged(_)
                | crate::grouping::CombineRefusal::MemberTaken(_) => C::ChangedMeanwhile,
            },
            // The release was read apart meanwhile.
            Self::Separation(crate::grouping::SeparationRefusal::NotPicked(_)) => {
                C::ChangedMeanwhile
            }
            // The candidate left, was imported or changed under the request,
            // or the import asking ended meanwhile.
            Self::CandidateState(
                crate::candidate_standing::CandidateStateRefusal::NoState(_)
                | crate::candidate_standing::CandidateStateRefusal::FilesChanged { .. }
                | crate::candidate_standing::CandidateStateRefusal::MetadataChanged { .. }
                | crate::candidate_standing::CandidateStateRefusal::CoverChanged(_)
                | crate::candidate_standing::CandidateStateRefusal::Superseded(_)
                | crate::candidate_standing::CandidateStateRefusal::NoLookup(_)
                | crate::candidate_standing::CandidateStateRefusal::NotScanned(_)
                | crate::candidate_standing::CandidateStateRefusal::NotOwner { .. }
                | crate::candidate_standing::CandidateStateRefusal::NoDraft(_),
            ) => C::ChangedMeanwhile,
            Self::DiscogsKey(error) => match **error {
                crate::DiscogsKeyError::Keyring(_) | crate::DiscogsKeyError::Preferences(_) => {
                    C::Config
                }
                crate::DiscogsKeyError::Task(_) | crate::DiscogsKeyError::Missing => C::Internal,
                crate::DiscogsKeyError::NoVerdict(ref error) => error.category(),
            },
            Self::Scan(_)
            | Self::InvalidFolder(_)
            | Self::UnreadableAudio(_)
            | Self::FileTags { .. }
            | Self::FileNotOnThisDevice { .. }
            | Self::UnusableFile { .. }
            | Self::DocumentRead { .. }
            | Self::LocalCover { .. }
            | Self::DecodeVerification { .. }
            | Self::SourceRead { .. }
            | Self::TooManyFilesAtOnce(_)
            | Self::WatchedFolder(_)
            | Self::Watch { .. } => C::Import,
        }
    }
}

#[cfg(test)]
#[path = "error_tests.rs"]
pub mod tests;
