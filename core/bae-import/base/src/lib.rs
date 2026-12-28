//! The values import's domains and its service share, and the reading of a
//! folder: the candidate key and watched paths, the drafts, the folder scanner,
//! file tags and their snapshots, CUE sheets, Disc IDs, a candidate's
//! documents and left-out inputs, audio layout and probes, cover art, the
//! triage of a candidate, the track table, a pane's session values, a
//! candidate's stored standing, and [`ImportError`] with every type it names.
//! None of it writes a table, so a change to the tables or the service
//! recompiles none of it.

pub mod apply_steps;
pub mod assemble;
pub mod audio_layout;
pub mod candidate_documents;
pub mod candidate_key;
pub mod candidate_search;
pub mod candidate_standing;
pub mod catalog_sessions;
pub mod cover_art;
#[doc(hidden)]
pub mod cue_sheet;
pub mod discid;
pub mod error;
pub mod file_evidence;
pub mod file_metadata_seed;
pub mod file_tag_mapper;
pub mod file_tag_reader;
pub mod file_tag_snapshot;
pub mod folder_scan_status;
pub mod folder_scanner;
pub mod grouping;
pub mod import_failure;
pub mod left_out;
pub mod library_documents;
pub mod mapping;
pub mod pane;
pub mod probe;
pub mod reading_draft;
pub mod release_candidate;
pub mod release_save;
pub mod rip_reading;
pub mod session;
#[cfg(any(test, feature = "test-utils"))]
pub mod test_fixtures;
#[cfg(any(test, feature = "test-instrumentation"))]
pub mod test_reads;
pub mod track_numbers;
pub mod track_table;
pub mod triage;
pub mod types;
pub mod volume;
pub mod watched_folder;
pub mod watched_path;

pub use apply_steps::{CatalogApplyId, CatalogApplyStep, CatalogApplySteps};
pub use candidate_documents::DocumentRefusal;
pub use candidate_key::CandidateKey;
pub use candidate_search::{SearchHead, SearchStatus, SourceSearch, TypedSearchHead};
pub use candidate_standing::{
    Admission, CandidateFiles, CandidateRuntimeSnapshot, CandidateRuntimeView,
    IdentificationInFlight, IdentificationRuntime, IdentifyRunId, ImportInFlight, MetadataAuthor,
    ProvenanceContradiction, SaveFailure, SavingAnswer, ShownIdentifyState, ShownState,
};
pub use catalog_sessions::{CatalogSessionError, CatalogSessions, DiscogsKeyError};
pub use cover_art::CoverSelection;
pub use cover_art::{CoverChoice, CoverImageSource, CoverRefusal, ImportPicture, PictureError};
pub use error::ImportError;
pub use file_evidence::{EvidenceSignal, FileEvidence};
pub use folder_scan_status::{
    FolderScanStatus, StoredRootScan, StoredScan, StoredScanOutcome, UnwatchedCause,
    UnwatchedReason, WatchRefusal, WatchedFolderScanStatus,
};
pub use folder_scanner::{
    FolderCandidate, FolderReleaseDecision, FolderReleaseDecisionKey, InvalidCandidate,
    InvalidReason, ReleaseFileScope, ReleasePart,
};
pub use grouping::GroupingBlock;
pub use import_failure::ImportFailure;
pub use library_documents::LibraryDocumentError;
#[cfg(any(test, feature = "test-utils"))]
pub use mapping::mapping_tracks;
pub use mapping::{
    file_name, FileAudition, MappingFile, MappingFileRow, MappingImage, MappingRole, MappingTable,
};
pub use release_save::{ReleaseSaveId, ReleaseSaveWait};
pub use session::{MetadataPresentation, PaneCommand, PaneFailure, PaneOutcome};
pub use track_table::{
    MappingContainer, SheetBound, SheetGroup, SheetLine, SheetLineChoices, SheetLines,
    TrackArtistDisplay, TrackAudition, TrackSource, TrackTableRow, TrackTableRun, TrackTableSide,
};
#[cfg(any(test, feature = "test-utils"))]
pub use triage::PendingState;
pub use triage::{
    BadgeTone, CandidateAction, CandidateActionBasis, CandidateActionGroup, CandidateLiveState,
    IdentificationStatus, IdentifyingStep, ImportedRelease, NeedsYouReason, PendingBadge,
    PendingStanding, TriageGroup, TriageImportStatus, TriagePlacement, TriageRow,
    TriageRuntimeFacts, TriageTab, TriageTabCounts,
};
pub use types::ImportCommand;
pub use types::ReleaseLink;
pub use types::{
    credited_line, AlbumLine, AlbumPick, ArtistField, AudioFile, BarcodeChange, CandidateDraft,
    CandidateEditField, CandidateTrack, CreditPlace, Credited, CreditsEdit, DraftAlbum,
    DraftFieldEdit, DraftReleaseLines, DraftTrack, EditValidationError, LabelChange, LibraryDraft,
    LibraryTrack, ListRow, MetadataProvenance, PeopleStanding, PersonAssignment, PersonStanding,
    PressingChange, PressingFactEdit, PressingOffers, RawBarcodeEdit, RawLabelEdit,
    RawPressingEdit, RawReleaseEdit, RawTrackEdit, ReleaseDraft, ReleaseEditLoadError,
    ReleaseEditTrackContext, ReleaseMetadataEdit, ReleaseUserEdit, StandingCredit, SuggestedPerson,
    TrackBinding, TrackChange, TrackPersonAssignments, TrackUserEdit,
};
pub use types::{
    AppliedCatalog, AppliedValues, CoverKey, FormTrackRefusal, ReleaseEditDisplayContext,
    ReleaseEditForm, ReleaseEditHead, ReleaseEditSeed, ReleaseImage, TypedRowGone,
};
pub use types::{
    CandidateMetadataDraft, CueAnalyzedAudioFile, CueFlacAnalysis, ImportDestination, ImportPhase,
    ImportProgress, ImportStep, PrepareStep, TrackAudio, TrackFile,
};
pub use volume::check_period_minutes;
pub use volume::VolumeKind;
pub use watched_folder::WatchedFolder;
pub use watched_path::{RelativeFolder, WatchedPathError};

#[cfg(any(test, feature = "test-utils"))]
#[path = "lib_tests.rs"]
pub mod tests;
