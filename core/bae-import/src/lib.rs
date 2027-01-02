//! Import: watched folders and their scans, the candidates they hold and
//! the drafts a person shapes, identification against the catalogs, and the
//! import that writes a candidate's release into the library's store.

// Import is desktop-only: a phone browses, plays and casts, and neither imports
// nor edits a release's metadata, so no phone build includes this crate, and a
// phone's library holds none of its tables (bae-app-base's schema.toml).
// The pane's SQL names bae-playback's preview row (`PreviewedWindow`), so the
// crate links with no Rust path naming it.
extern crate bae_playback as _;

pub use bae_import_base::apply_steps;
pub use bae_import_base::assemble;
pub use bae_import_base::audio_layout;
use bae_import_base::candidate_documents;
pub use bae_import_base::candidate_key;
pub use bae_import_list::candidate_detail;
pub(crate) mod candidate_runtime;
pub use bae_import_base::candidate_search;
use bae_import_base::candidate_standing;
pub use bae_import_base::cover_art;
mod cover_copies;
#[doc(hidden)]
pub use bae_import_base::cue_sheet;
pub use bae_import_base::discid;
mod event_bus;
pub mod extraction;
use bae_import_base::document_reading;
use bae_import_base::file_metadata_seed;
pub use bae_import_base::file_tag_mapper;
use bae_import_base::file_tag_reader;
use bae_import_base::file_tag_snapshot;
pub use bae_import_base::folder_scan_status;
pub use bae_import_base::folder_scanner;
pub(crate) mod folder_state_commit;
pub use bae_import_base::grouping;
mod handle;
pub mod identification;
pub mod identify_service;
pub(crate) mod import_cancel;
use bae_import_base::left_out;
mod library_audio;
use bae_import_base::library_documents;
pub use bae_import_base::library_documents::LibraryDocumentError;
pub use bae_import_list::list;
pub mod loudness;
pub use bae_import_base::mapping;
pub use bae_import_base::pane;
pub use bae_import_base::track_table::{
    MappingContainer, SheetBound, SheetGroup, SheetLine, SheetLineChoices, SheetLines,
    TrackArtistDisplay, TrackAudition, TrackSource, TrackTableRow, TrackTableRun, TrackTableSide,
};
pub use picked_servers::{ask_as_now_picked, ask_as_picked};
mod picked_servers;
mod pictures;
pub use bae_import_base::probe;
pub use bae_import_base::reading_draft;
pub use bae_import_base::release_candidate;
pub use bae_pictures::AskedTurn;
mod release_editor;
mod release_reads;
mod scan_counts;
pub use bae_import_base::rip_reading;
mod scan_passes;
pub use bae_import_list::selection;
pub mod service;
pub use bae_import_base::session;
pub(crate) mod shared_album;
mod stored_end;
pub use bae_import_list as import_list;
pub use bae_import_tables as tables;
#[cfg(any(test, feature = "test-utils"))]
pub mod test_fixtures;
#[cfg(any(test, feature = "test-utils"))]
pub mod test_imports;
use bae_import_base::track_numbers;
pub use bae_import_base::triage;
use bae_import_base::types;
use bae_import_base::volume;
pub use bae_import_base::watched_folder;
pub use bae_import_base::watched_path;
#[cfg(any(test, feature = "test-utils"))]
pub use bae_import_tables::test_searches;
#[cfg(any(test, feature = "test-utils"))]
pub use bae_import_tables::test_verdicts;
mod watching;

pub use bae_import_base::volume::check_period_minutes;
pub use bae_import_base::volume::VolumeKind;
pub use bae_import_base::watched_path::{RelativeFolder, WatchedPathError};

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
    /// The import list's own tables in that store, which the list's reads and
    /// the pane's read.
    list: import_list::ImportList,
    /// The catalogs as this library may ask them.
    catalogs: CatalogSessions,
    /// The provider images candidates' covers are fetched through.
    remote_images: bae_local_cache::images::RemoteImageCache,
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
    /// How far the scans of whole watched folders have got, which the scan
    /// passes count and the apps follow.
    scan_counter: scan_counts::ScanCounter,
    /// The handle of the worker's running import, which drops its work: shared
    /// by the handle whose cancels end imports and the worker that runs them.
    import_cancels: import_cancel::ImportCancels,
    /// Wakes the fetches of picks' covers that wait for one they replaced, as
    /// each fetch stops.
    pick_cover_stops: std::sync::Arc<tokio::sync::watch::Sender<()>>,
    /// How many times a fetch of a pick's cover waited for one it replaced,
    /// which a test waits on.
    #[cfg(test)]
    pick_cover_waits: std::sync::Arc<tokio::sync::watch::Sender<usize>>,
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
        tables: tables::ImportTables,
        list: import_list::ImportList,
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
            list,
            store,
            records,
            cover_lists,
            catalogs,
            remote_images,
            clock,
            ids,
            files,
            file_tags,
            directories: std::sync::Arc::new(folder_scanner::OsDirectoryReader),
            folder_state_commit: folder_state_commit::FolderStateCommit::new(),
            scan_counter: scan_counts::ScanCounter::new(),
            import_cancels: import_cancel::ImportCancels::new(),
            pick_cover_stops: std::sync::Arc::new(tokio::sync::watch::Sender::new(())),
            #[cfg(test)]
            pick_cover_waits: std::sync::Arc::new(tokio::sync::watch::Sender::new(0)),
            diagnostics,
            closing,
        }
    }
}

pub use bae_import_base::apply_steps::{CatalogApplyId, CatalogApplyStep, CatalogApplySteps};
pub use bae_import_base::candidate_documents::DocumentRefusal;
pub use bae_import_base::candidate_key::CandidateKey;
pub use bae_import_base::candidate_search::{
    SearchHead, SearchStatus, SourceSearch, TypedSearchHead,
};
pub use bae_import_base::candidate_standing::{
    Admission, CandidateFiles, CandidateRuntimeSnapshot, CandidateRuntimeView,
    IdentificationInFlight, IdentificationRuntime, IdentifyRunId, ImportInFlight, MetadataAuthor,
    ProvenanceContradiction, SaveFailure, SavingAnswer, ShownIdentifyState, ShownState,
};
pub use bae_import_base::catalog_sessions::{
    CatalogSessionError, CatalogSessions, DiscogsKeyError,
};
pub use bae_import_base::cover_art::CoverSelection;
pub use bae_import_base::cover_art::{
    CoverChoice, CoverImageSource, CoverRefusal, ImportPicture, PictureError,
};
pub use bae_import_base::error::ImportError;
pub use bae_import_base::file_evidence::{EvidenceSignal, FileEvidence};
pub use bae_import_base::folder_scan_status::{
    FolderScanStatus, StoredRootScan, StoredScan, StoredScanOutcome, UnwatchedCause,
    UnwatchedReason, WatchRefusal, WatchedFolderScanStatus,
};
pub use bae_import_base::folder_scanner::{
    FolderCandidate, FolderReleaseDecision, FolderReleaseDecisionKey, InvalidCandidate,
    InvalidReason, ReleaseFileScope, ReleasePart,
};
pub use bae_import_base::grouping::GroupingBlock;
pub use bae_import_base::import_failure::ImportFailure;
#[cfg(any(test, feature = "test-utils"))]
pub use bae_import_base::mapping::mapping_tracks;
pub use bae_import_base::mapping::{
    file_name, FileAudition, MappingFile, MappingFileRow, MappingImage, MappingRole, MappingTable,
};
pub use bae_import_base::session::{MetadataPresentation, PaneCommand, PaneFailure, PaneOutcome};
#[cfg(any(test, feature = "test-utils"))]
pub use bae_import_list::TEST_SCHEMA;
#[cfg(any(test, feature = "test-utils"))]
pub use candidate_detail::CandidateDraftPane;
#[cfg(any(test, feature = "test-utils"))]
pub use candidate_detail::ImportCandidateDetail;
pub use candidate_detail::{
    CandidateDraftSummary, CandidateImportStatus, CandidatePanePlacement, CandidateStage,
    ImportCandidateHead, LeftOutAudio,
};
pub use candidate_runtime::CandidateRuntime;
pub(crate) use candidate_runtime::CandidateWork;
pub use candidate_runtime::ImportPercentsWatch;
#[cfg(any(test, feature = "test-utils"))]
pub use candidate_runtime::{
    CandidateRuntimeChange, CandidateRuntimeChanges, IdentificationCounts,
};
pub use cover_copies::{content_type_of, cover_copies_of, make_cover_copies};
pub use event_bus::{ImportEvent, ImportEventBus, ImportEvents, ScanEvent};
#[cfg(any(test, feature = "test-utils"))]
pub use event_bus::{ImportProgressFeed, ScanEvents};
pub(crate) use folder_state_commit::{FolderStateCommit, FolderStateCommitGuard};
#[cfg(any(test, feature = "test-utils"))]
pub use handle::ImportCandidateSnapshot;
pub(crate) use handle::{external_metadata_with_cover, CheckWrite, VerdictWrite};
pub use handle::{GroupedSearchResults, ImportServiceHandle, ImportStart};
pub use identification::IdentificationHandle;
pub use identify_service::{IdentifyService, RunAnswer, RunReport};
#[cfg(any(test, feature = "test-utils"))]
pub use list::{FollowedImportList, ImportListRead, ImportQueueSummary};
pub use list::{
    ImportGroupHeader, ImportGroupMember, ImportListCount, ImportListFolds, ImportListItem,
    ImportListOrder, ImportListRequest, ImportListView, ImportWindow, NarrowedCount, PendingFilter,
    PendingFilterEntry, SearchText,
};
#[cfg(any(test, feature = "test-utils"))]
pub use release_editor::ReleaseEditParts;
pub use release_editor::{
    GonePick, LiveReleaseEditPart, LostTrackData, ReleaseEditError, ReleaseEditor,
};
pub use release_reads::ReleaseReads;
pub use scan_counts::{FolderCount, ScanCounts, ScanCountsWatch, ScansRunningWatch};
#[cfg(any(test, feature = "test-utils"))]
pub use scan_passes::store_scan_item;
pub use service::ImportService;
pub use tables::preparations::{CandidateAsRead, CandidatePreparation, CoverAsRead};
pub use tables::CandidateStanding;

#[cfg(any(test, feature = "test-utils"))]
pub use bae_import_base::triage::PendingState;
pub use bae_import_base::triage::{
    BadgeTone, CandidateAction, CandidateActionBasis, CandidateActionGroup, CandidateLiveState,
    IdentificationStatus, IdentifyingStep, ImportedRelease, NeedsYouReason, PendingBadge,
    PendingStanding, TriageGroup, TriageImportStatus, TriagePlacement, TriageRow,
    TriageRuntimeFacts, TriageTab, TriageTabCounts,
};
pub use bae_import_base::types::ImportCommand;
pub use bae_import_base::types::ReleaseLink;
pub use bae_import_base::types::{
    credited_line, AlbumLine, AlbumPick, ArtistField, AudioFile, BarcodeChange, CandidateDraft,
    CandidateEditField, CandidateTrack, CreditPlace, Credited, CreditsEdit, DraftAlbum,
    DraftFieldEdit, DraftReleaseLines, DraftTrack, EditValidationError, LabelChange, LibraryDraft,
    LibraryTrack, ListRow, MetadataProvenance, PeopleStanding, PersonAssignment, PersonStanding,
    PressingChange, PressingFactEdit, PressingOffers, RawBarcodeEdit, RawLabelEdit,
    RawPressingEdit, RawReleaseEdit, RawTrackEdit, ReleaseDraft, ReleaseEditLoadError,
    ReleaseEditTrackContext, ReleaseMetadataEdit, ReleaseUserEdit, StandingCredit, SuggestedPerson,
    TrackBinding, TrackChange, TrackPersonAssignments, TrackUserEdit,
};
pub use bae_import_base::types::{
    AppliedCatalog, AppliedValues, CoverKey, FormTrackRefusal, ReleaseEditDisplayContext,
    ReleaseEditForm, ReleaseEditHead, ReleaseEditSeed, ReleaseImage, TypedRowGone,
};
pub use bae_import_base::types::{
    CandidateMetadataDraft, CueAnalyzedAudioFile, CueFlacAnalysis, ImportDestination, ImportPhase,
    ImportProgress, ImportStep, PrepareStep, TrackAudio, TrackFile,
};
pub use bae_import_base::watched_folder::WatchedFolder;

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
