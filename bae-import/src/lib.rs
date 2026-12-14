//! Import: watched folders and their scans, the candidates they hold and
//! the drafts a person shapes, identification against the catalogs, and the
//! import that writes a candidate's release into the library's store.

// Import is desktop-only: a phone browses, plays and casts, and neither imports
// nor edits a release's metadata, so no phone build includes this crate, and a
// phone's library holds none of its tables (bae-app-base's schema.toml).
// The pane's SQL names bae-playback's preview row (`PreviewedWindow`), so the
// crate links with no Rust path naming it.
extern crate bae_playback as _;

pub mod apply_steps;
pub mod assemble;
pub mod audio_layout;
pub mod candidate_detail;
pub mod candidate_key;
pub(crate) mod candidate_runtime;
pub mod candidate_search;
mod catalog_sessions;
pub mod cover_art;
mod cover_copies;
#[doc(hidden)]
pub mod cue_sheet;
pub mod discid;
mod error;
mod event_bus;
pub mod extraction;
mod file_evidence;
pub(crate) mod file_metadata_seed;
pub mod file_tag_mapper;
pub(crate) mod file_tag_reader;
pub(crate) mod file_tag_snapshot;
pub mod folder_scan_status;
pub mod folder_scanner;
pub(crate) mod folder_state_commit;
pub mod grouping;
mod handle;
pub mod identification;
pub mod identify_service;
pub(crate) mod import_cancel;
mod import_failure;
pub(crate) mod left_out;
mod library_audio;
mod library_documents;
pub use library_documents::LibraryDocumentError;
pub mod list;
pub mod loudness;
mod metadata_source_switch;
pub use metadata_source_switch::stop_asking_metadata_source;
pub mod mapping;
mod track_table;
pub use track_table::{
    MappingContainer, SheetBound, SheetBoundAudio, SheetGroup, TrackArtistDisplay, TrackAudition,
    TrackSource, TrackTableRow, TrackTableRun, TrackTableSide,
};
pub mod pane;
mod pictures;
pub use bae_pictures::AskedTurn;
pub use pictures::PictureError;
pub mod preparations;
pub mod probe;
pub mod reading_draft;
pub mod release_candidate;
mod release_editor;
mod release_reads;
pub mod rip_reading;
mod scan_passes;
pub mod selection;
pub mod service;
pub mod session;
pub(crate) mod shared_album;
pub mod tables;
#[cfg(any(test, feature = "test-utils"))]
pub mod test_fixtures;
#[cfg(any(test, feature = "test-utils"))]
pub mod test_imports;
#[cfg(any(test, feature = "test-utils"))]
pub mod test_verdicts;
pub(crate) mod track_numbers;
pub mod triage;
mod types;
pub(crate) mod volume;
pub mod watched_folder;
mod watching;

pub use tables::watched_path::{RelativeFolder, WatchedPathError};
pub use volume::check_period_minutes;
pub use volume::VolumeKind;

/// The import service's shared dependencies: the store it reads and writes,
/// import's tables over it, coven's clock and id sources, the lock that
/// serializes folder-state commits, and the channel every import event goes
/// out on.
///
/// [`service::ImportService::start`] builds one and hands it to the service
/// handle and to every folder scan, which is why it is declared here rather
/// than in either of those modules — its fields stay private to `import`.
#[derive(Clone)]
pub(crate) struct ImportServices {
    event_tx: ImportEventBus,
    /// The library's store, which import reads and writes directly.
    store: bae_store::Store,
    /// The library's records, which import reads where it links a candidate to
    /// the library.
    records: bae_records::Records,
    /// The lists of the pictures the catalogs offered each library release,
    /// which import fetches and stores.
    cover_lists: bae_records::ReleaseCoverLists,
    /// Import's own tables in that store, and the one writer of candidates'
    /// stored state.
    tables: tables::ImportTables,
    /// The catalogs as this library may ask them.
    catalogs: CatalogSessions,
    /// The provider images candidates' covers and new artists' pictures are
    /// fetched through.
    remote_images: bae_local_cache::images::RemoteImageCache,
    /// The library's profiles, whose languages an import looks up its new
    /// people in.
    profiles: bae_members::Profiles,
    clock: coven::ClockRef,
    ids: coven::IdSourceRef,
    /// The installation's budget of open files, which every read of a file
    /// that import and its scans make takes its place from.
    files: coven::FileBudget,
    /// What reads a folder's audio files for their embedded tags. Held here
    /// rather than reached for, so a test can hand the scan a reader whose
    /// answers — and whose count of calls — it decides.
    file_tags: std::sync::Arc<dyn file_tag_reader::FileTagReader>,
    /// What lists a folder's entries for a scan. Held for the same reason as
    /// `file_tags`: a test can hand the scan a reader that holds one folder's
    /// listing closed, and observe what the scan has announced by then.
    directories: std::sync::Arc<dyn folder_scanner::DirectoryReader>,
    folder_state_commit: folder_state_commit::FolderStateCommit,
    /// The imports between their claim and their end, which a person can
    /// cancel: shared by the handle that claims and cancels them and the
    /// worker that runs them.
    import_cancels: import_cancel::ImportCancels,
    /// Where a panic in import or scan work is reported as the bug it is.
    diagnostics: bae_diagnostics::Diagnostics,
    /// Cancelled when the library closes, before its store does: the live
    /// reads import opens end with it.
    closing: tokio_util::sync::CancellationToken,
}

impl ImportServices {
    pub(crate) fn new(
        event_tx: ImportEventBus,
        store: bae_store::Store,
        records: bae_records::Records,
        cover_lists: bae_records::ReleaseCoverLists,
        catalogs: CatalogSessions,
        remote_images: bae_local_cache::images::RemoteImageCache,
        profiles: bae_members::Profiles,
        tables: tables::ImportTables,
        clock: coven::ClockRef,
        ids: coven::IdSourceRef,
        files: coven::FileBudget,
        file_tags: std::sync::Arc<dyn file_tag_reader::FileTagReader>,
        diagnostics: bae_diagnostics::Diagnostics,
        closing: tokio_util::sync::CancellationToken,
    ) -> Self {
        Self {
            event_tx,
            tables,
            store,
            records,
            cover_lists,
            catalogs,
            remote_images,
            profiles,
            clock,
            ids,
            files,
            file_tags,
            directories: std::sync::Arc::new(folder_scanner::OsDirectoryReader),
            folder_state_commit: folder_state_commit::FolderStateCommit::new(),
            import_cancels: import_cancel::ImportCancels::new(),
            diagnostics,
            closing,
        }
    }
}

pub(crate) use apply_steps::CatalogApplyId;
pub use apply_steps::{CatalogApplyStep, CatalogApplySteps, ShownCatalogApply};
#[cfg(any(test, feature = "test-utils"))]
pub use candidate_detail::CandidateDraftPane;
#[cfg(any(test, feature = "test-utils"))]
pub use candidate_detail::ImportCandidateDetail;
pub(crate) use candidate_detail::ListedRelease;
pub use candidate_detail::{
    CandidateDraftSummary, CandidateImportStatus, CandidatePanePlacement, CandidateStage,
    ImportCandidateHead, LeftOutAudio,
};
pub use candidate_key::CandidateKey;
pub use candidate_runtime::CandidateRuntime;
pub(crate) use candidate_runtime::CandidateWork;
pub use candidate_runtime::ImportPercentsWatch;
pub use candidate_runtime::{
    Admission, CandidateFiles, CandidateRuntimeSnapshot, CandidateRuntimeView,
    IdentificationInFlight, IdentificationRuntime, ImportInFlight, SaveFailure, SavingAnswer,
    ShownIdentifyState, ShownState,
};
#[cfg(any(test, feature = "test-utils"))]
pub use candidate_runtime::{
    CandidateRuntimeChange, CandidateRuntimeChanges, IdentificationCounts,
};
pub use candidate_search::{SearchHead, SearchStatus, SourceSearch, TypedSearchHead};
pub use catalog_sessions::{CatalogSessionError, CatalogSessions, DiscogsKeyError};
pub use cover_art::CoverSelection;
pub use cover_art::{CoverChoice, CoverImageSource, CoverRefusal, ImportPicture};
pub use cover_copies::{content_type_of, cover_copies_of, make_cover_copies};
pub use error::ImportError;
pub use event_bus::{ImportEvent, ImportEventBus, ImportEvents, ScanEvent};
#[cfg(any(test, feature = "test-utils"))]
pub use event_bus::{ImportProgressFeed, ScanEvents};
pub use file_evidence::{EvidenceSignal, FileEvidence};
pub use folder_scan_status::{
    FolderScanAlert, FolderScanProblem, FolderScanProgress, FolderScanStatus, RaisedScanAlerts,
    ScanningFolder, StoredRootScan, StoredScan, StoredScanOutcome, UnwatchedCause, UnwatchedReason,
    WatchRefusal, WatchedFolderScanStatus,
};
pub use folder_scanner::{
    FolderCandidate, FolderReleaseDecision, FolderReleaseDecisionKey, InvalidCandidate,
    InvalidReason, ReleaseFileScope, ReleasePart,
};
pub(crate) use folder_state_commit::{FolderStateCommit, FolderStateCommitGuard};
pub use grouping::GroupingBlock;
#[cfg(any(test, feature = "test-utils"))]
pub use handle::ImportCandidateSnapshot;
pub(crate) use handle::{external_metadata_with_cover, VerdictWrite};
pub use handle::{
    CandidateStanding, DocumentRefusal, GroupedSearchResults, ImportServiceHandle, ImportStart,
};
pub use identification::IdentificationHandle;
pub use identify_service::{IdentifyRunId, IdentifyService};
pub use import_failure::{ImportFailure, ImportFailureReason};
#[cfg(any(test, feature = "test-utils"))]
pub use list::{FollowedImportList, ImportListRead};
pub use list::{
    ImportCounts, ImportGroupHeader, ImportGroupMember, ImportListCount, ImportListFolds,
    ImportListItem, ImportListOpening, ImportListOrder, ImportListRequest, ImportListReveal,
    ImportListView, ImportListViewChange, ImportQueueSummary, ImportWindow, NarrowedCount,
    PendingFilter, PendingFilterEntry, SearchText,
};
#[cfg(any(test, feature = "test-utils"))]
pub use mapping::mapping_tracks;
pub use mapping::{
    FileAudition, MappingFile, MappingFileRow, MappingImage, MappingRole, MappingTable,
};
pub use preparations::{
    CandidateAsRead, CandidatePreparation, MetadataAuthor, ProvenanceContradiction,
};
#[cfg(any(test, feature = "test-utils"))]
pub use release_editor::ReleaseEditParts;
pub use release_editor::{
    GonePick, LiveReleaseEditPart, LostTrackData, ReleaseEditError, ReleaseEditor,
};
pub use release_reads::ReleaseReads;
#[cfg(any(test, feature = "test-utils"))]
pub use scan_passes::store_scan_item;
pub use service::ImportService;
pub use session::{MetadataPresentation, PaneCommand, PaneFailure, PaneOutcome};
include!(concat!(env!("OUT_DIR"), "/schema.rs"));
pub use tables::{
    CoverFetch, CoverGallery, CoverGalleryRequest, CoverGallerySnapshot, CoverKey,
    FolderImageFocus, FolderImages, FolderImagesRequest, FolderImagesSnapshot, GalleryCover,
    GalleryLabel,
};

/// The schema this crate's tests open their stores on: the local cache's
/// part, records' and release storage's parts, people's and membership's,
/// preferences', playback's and import's.
#[cfg(any(test, feature = "test-utils"))]
pub const TEST_SCHEMA: bae_store::Schema = bae_store::Schema::new(&[
    bae_store::SCHEMA_PARTS,
    bae_local_cache::SCHEMA_PARTS,
    bae_records::SCHEMA_PARTS,
    bae_members::SCHEMA_PARTS,
    bae_preferences::SCHEMA_PARTS,
    bae_playback::SCHEMA_PARTS,
    SCHEMA_PARTS,
]);

#[cfg(any(test, feature = "test-utils"))]
pub use triage::PendingState;
pub use triage::{
    BadgeTone, CandidateAction, CandidateActionBasis, CandidateLiveState, IdentificationStatus,
    IdentifyingStep, ImportedRelease, NeedsYouReason, PendingBadge, PendingStanding, TriageGroup,
    TriageImportStatus, TriagePlacement, TriageRow, TriageRuntimeFacts, TriageTab, TriageTabCounts,
};
pub use types::ImportCommand;
pub use types::ReleaseLink;
pub use types::{
    credited_line, AlbumLine, AlbumPick, ArtistField, AudioFile, CandidateDraft,
    CandidateEditField, CandidateTrack, Credited, DraftAlbum, DraftFieldEdit, DraftReleaseLines,
    DraftTrack, EditValidationError, LibraryDraft, LibraryTrack, ListRow, MetadataProvenance,
    PeopleStanding, PersonAssignment, PersonStanding, PressingFactEdit, PressingOffers,
    RawLabelEdit, RawPressingEdit, RawReleaseEdit, RawTrackEdit, ReleaseDraft,
    ReleaseEditLoadError, ReleaseEditTrackContext, ReleaseMetadataEdit, ReleaseUserEdit,
    StandingCredit, SuggestedPerson, TrackBinding, TrackPersonAssignments, TrackUserEdit,
};
pub use types::{
    AppliedCatalog, ReleaseEditDisplayContext, ReleaseEditForm, ReleaseEditHead, ReleaseEditSeed,
    ReleaseImage,
};
pub use types::{
    CandidateMetadataDraft, CueAnalyzedAudioFile, CueFlacAnalysis, ImportDestination, ImportPhase,
    ImportProgress, ImportStep, PrepareStep, TrackAudio, TrackFile,
};
pub use watched_folder::WatchedFolder;

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
