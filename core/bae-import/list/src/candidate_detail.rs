//! One candidate as its pane shows it: the head, where the candidate stands
//! (its folder, what identification and an import say about it, and the stage
//! its live standing puts it at), and the parts of its draft, what it files
//! under, which the pane reads one by one.

use bae_import_base::cover_art::CoverChoice;
use bae_import_base::folder_scanner::FolderCandidate;
#[cfg(any(test, feature = "test-utils"))]
use bae_import_base::mapping::MappingTable;
use bae_import_base::triage::{CandidateLiveState, CandidateRowState, TriageImportStatus};
use bae_import_base::types::{MetadataProvenance, RawReleaseEdit, ReleaseLink};
use bae_import_base::{ImportFailure, ImportedRelease};
use bae_records::LibraryStatus;

/// The folder's audio files no draft track reads, in the folder's order.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct LeftOutAudio {
    pub file_count: u32,
    /// The files, by path.
    pub files: Vec<String>,
}

/// Where the list places one release, as its row in the list's placement
/// (`import_list_placement`) holds it: what its commands are decided from,
/// and where it stands among Found's states.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedRelease {
    pub basis: bae_import_base::CandidateActionBasis,
    pub row: CandidateRowState,
}

/// Where the queue places the candidate a pane shows, with what the pane
/// states beside it. A Done candidate's pane is the library release it became,
/// so it carries nothing the candidate's draft says: the folder check is a
/// queued candidate's alone.
#[derive(Debug, Clone, PartialEq)]
pub enum CandidatePanePlacement {
    /// In Pending.
    Pending {
        /// The check against the folder the candidate's found release did
        /// not pass, stated beside its Import: the one the candidate's
        /// stored verdict decides on.
        folder_check: Option<bae_identify::FolderCheck>,
    },
    Skipped,
    /// In the library.
    Done,
}

/// Where a candidate's import stands for the pane that shows the candidate:
/// running now, or the outcome the last one left in the tables. The pane
/// draws a different surface for each, so the three are one value rather
/// than a row's stored outcome beside a live flag.
#[derive(Debug, Clone, PartialEq)]
pub enum CandidateImportStatus {
    /// An import runs, at this step.
    Importing {
        step: bae_import_base::ImportStep,
    },
    /// The release this device imported from the candidate's files.
    Complete {
        release: bae_import_base::ImportedRelease,
    },
    Error {
        failure: bae_import_base::ImportFailureReason,
    },
    /// A release read from several folders that cannot be worked on as it
    /// stands, and why.
    Blocked {
        reason: bae_import_base::GroupingBlock,
    },
}

impl CandidateImportStatus {
    /// Whether an import of the candidate runs or has finished, after which what it would
    /// import is settled.
    pub fn import_started(&self) -> bool {
        matches!(self, Self::Importing { .. } | Self::Complete { .. })
    }

    /// Where a candidate's import stands: the step running now, else what
    /// the last one left in the tables.
    pub fn standing(
        running: Option<bae_import_base::ImportStep>,
        imported: Option<&bae_import_base::ImportedRelease>,
        blocked: Option<&bae_import_base::GroupingBlock>,
        failure: Option<&bae_import_base::ImportFailureReason>,
    ) -> Option<Self> {
        match running {
            Some(step) => Some(Self::Importing { step }),
            None => {
                bae_import_base::triage::import_status_of(imported, blocked, failure).map(Self::of)
            }
        }
    }

    /// The failure of the last import that a candidate shows: an attempt
    /// running now has an earlier failure behind it.
    pub fn shown_failure(importing: bool, failure: Option<ImportFailure>) -> Option<ImportFailure> {
        if importing {
            None
        } else {
            failure
        }
    }

    pub fn of(stored: TriageImportStatus) -> Self {
        match stored {
            TriageImportStatus::Complete { release } => Self::Complete { release },
            TriageImportStatus::Error { failure } => Self::Error { failure },
            TriageImportStatus::Blocked { reason } => Self::Blocked { reason },
        }
    }
}

/// One candidate's head, as its pane reads it: the folder, what the queue
/// makes of it, where it stands, and whether this device
/// imported a release from it.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportCandidateHead {
    pub candidate: FolderCandidate,
    /// The fingerprint of the candidate's audio files, which moves when an
    /// audio file's tags can have changed.
    pub file_metadata_identity: String,
    /// How many folders the candidate's files come from, as SQL counts
    /// them, when they come from several; 0 when they come from one folder.
    pub part_count: u64,
    pub actionable: bool,
    pub skipped: bool,
    /// Where the queue places the candidate, with what the pane states beside
    /// it.
    pub placement: CandidatePanePlacement,
    /// What is running for the candidate right now, and the commands its row
    /// offers with it.
    pub live: CandidateLiveState,
    /// Where the candidate's import stands for the pane: the one running now,
    /// or what the last one left in the tables.
    pub import_status: Option<CandidateImportStatus>,
    /// The rate at which the candidate's audio rules out a CD rip, once
    /// identification settled its signals and found one.
    pub not_cd_rate: Option<u32>,
    pub stage: CandidateStage,
}

/// One candidate, whole, as the tests read it: its head and, unless this
/// device imported a release from it, its draft.
#[cfg(any(test, feature = "test-utils"))]
#[derive(Debug, Clone, PartialEq)]
pub struct ImportCandidateDetail {
    pub head: ImportCandidateHead,
    pub draft: Option<CandidateDraftPane>,
    /// The identify state the stored verdict stands back up as, which the
    /// listed candidate reads.
    pub resumed_identify_state: bae_identify::IdentifyStateView,
    /// The Disc IDs and barcodes that name a file of the candidate, which the
    /// listed candidate reads.
    pub file_evidence: Vec<bae_import_base::FileEvidence>,
}

#[cfg(any(test, feature = "test-utils"))]
impl std::ops::Deref for ImportCandidateDetail {
    type Target = ImportCandidateHead;

    fn deref(&self) -> &ImportCandidateHead {
        &self.head
    }
}

#[cfg(any(test, feature = "test-utils"))]
impl ImportCandidateDetail {
    /// Whether this device imported a release from the candidate's files.
    pub fn is_added(&self) -> bool {
        matches!(self.head.stage, CandidateStage::Imported { .. })
    }

    /// Where the pane opens on the candidate; the draft's when it stands
    /// imported.
    pub fn opens_on(&self) -> bae_import_base::MetadataPresentation {
        match &self.head.stage {
            CandidateStage::Drafting { opens_on, .. } => *opens_on,
            CandidateStage::Imported { .. } => bae_import_base::MetadataPresentation::Draft,
        }
    }

    /// The failure the pane states for its last command.
    pub fn pane_failure(&self) -> Option<bae_import_base::PaneFailure> {
        match &self.head.stage {
            CandidateStage::Drafting { pane_failure, .. } => pane_failure.clone(),
            CandidateStage::Imported { .. } => None,
        }
    }

    /// The failure the candidate's last import attempt left.
    pub fn failure(&self) -> Option<ImportFailure> {
        match &self.head.stage {
            CandidateStage::Drafting { failure, .. } => failure.clone(),
            CandidateStage::Imported { .. } => None,
        }
    }

    /// The candidate's draft and what goes with it; `None` once this device
    /// imported its files, when it holds none.
    pub fn draft(&self) -> Option<&CandidateDraftPane> {
        self.draft.as_ref()
    }
}

/// What a candidate's pane draws besides its folder: the failure its last
/// attempt left, the failure of its last command and where it opens, or, once
/// this device imported the candidate's files, the library release it became,
/// the candidate holding no draft.
#[derive(Debug, Clone, PartialEq)]
pub enum CandidateStage {
    Drafting {
        failure: Option<ImportFailure>,
        /// The failure the pane states for its last command, when it failed.
        pane_failure: Option<bae_import_base::PaneFailure>,
        /// Where the pane opens on the candidate.
        opens_on: bae_import_base::MetadataPresentation,
    },
    /// An imported candidate's pane shows the folder's images, which the
    /// pane's images read returns, as its gallery, because the library
    /// release's editor lists the release's own files.
    Imported { release: ImportedRelease },
}

/// What a candidate's pane summarizes of its draft: the draft's values and the
/// state around them, which the pane's summary read returns.
#[derive(Debug, Clone, PartialEq)]
pub struct CandidateDraftSummary {
    pub picked_library_status: Option<LibraryStatus>,
    pub metadata_draft: RawReleaseEdit,
    /// The draft's title and the line its album credits print.
    pub album_line: bae_import_base::AlbumLine,
    /// The media and Discogs details the draft's pressing Add menus offer.
    pub pressing_offers: bae_import_base::PressingOffers,
    /// What the pane's summary states of the draft's release; `None` for a
    /// draft read from the files' own tags.
    pub release_lines: Option<bae_import_base::DraftReleaseLines>,
    pub metadata_draft_is_blank: bool,
    pub metadata_provenance: Option<MetadataProvenance>,
    /// What the candidate is linked to in the catalogs, which Unlink clears.
    pub release_link: Option<ReleaseLink>,
    pub cover: Option<CoverChoice>,
    /// Whether there is artwork to pick from: the catalog art of a linked
    /// release, an image of the folder, or an embedded picture of its audio.
    pub has_cover_options: bool,
    /// What the folder's audio is, summarized over its audio files; `None`
    /// for a folder with none.
    pub source_audio: Option<bae_records::source_audio::SourceAudioSummary>,
    /// How many tracks the draft holds.
    pub track_count: u32,
    /// How many of them nobody has named yet. Committing anyway titles each
    /// after its file.
    pub untitled_track_count: u32,
    /// Every catalog the linked release is described in, in the order
    /// surfaces list catalogs, while the candidate is actionable and linked
    /// to a release; `None` otherwise.
    pub records: Option<Vec<bae_catalogs::records::ReleaseRecord>>,
    /// The page the draft's Discogs data notice opens, when it shows one.
    pub discogs_page: Option<url::Url>,
}

/// A candidate's draft as the tests read it, once: the parts the pane reads
/// one by one, together.
#[cfg(any(test, feature = "test-utils"))]
#[derive(Debug, Clone, PartialEq)]
pub struct CandidateDraftPane {
    pub summary: CandidateDraftSummary,
    /// The library album an import of it files under.
    pub album: bae_import_base::DraftAlbum,
    /// The draft's album artists; `None` when the draft names none.
    pub album_people: Option<bae_import_base::ArtistField>,
    pub mapping: MappingTable,
    /// The audio an import of the draft leaves out; `None` where it takes all
    /// the folder's audio.
    pub left_out_audio: Option<LeftOutAudio>,
}

#[cfg(any(test, feature = "test-utils"))]
impl std::ops::Deref for CandidateDraftPane {
    type Target = CandidateDraftSummary;

    fn deref(&self) -> &CandidateDraftSummary {
        &self.summary
    }
}
