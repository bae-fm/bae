//! The identify pipeline's shapes as an MCP client reads them, mirroring
//! bae-identify's `IdentifyStateView`.

use super::*;

/// Mirrors bae-identify's `NotAskedReason`.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum AutomationNotAskedReason {
    /// The person left the value out of the run.
    LeftOut,
    /// No catalog the run asks answers this lookup.
    NoCatalog,
}

/// Mirrors bae-identify's `LookupView`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub(crate) enum AutomationLookupState {
    /// Not asked yet: the codes are still being read off the artwork.
    Queued,
    NotAsked {
        reason: AutomationNotAskedReason,
    },
    LookingUp,
    Found {
        count: u32,
        groups: Vec<AutomationReleaseGroup>,
    },
    NoMatch,
    Failed {
        failure: AutomationLookupFailure,
    },
}

/// Mirrors bae-identify's `FolderCheck`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub(crate) enum AutomationFolderCheck {
    SourceTracksUnknown,
    MediumDisagrees { folder: AutomationMediumConflict },
}

/// Mirrors bae-identify's `MediumConflict`.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum AutomationMediumConflict {
    CdRip,
    NotCdAudio,
}

/// Mirrors bae-identify's `ProviderCell`.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct AutomationProviderCell {
    pub source: AutomationLookupCatalog,
    pub lookup: AutomationLookupState,
}

/// Mirrors bae-identify's `SignalValueRow`.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct AutomationSignalValueRow {
    pub value: String,
    /// Whether the person left this value out of the run.
    pub excluded: bool,
    pub cells: Vec<AutomationProviderCell>,
}

/// Mirrors bae-identify's `DiscIdStepView`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub(crate) enum AutomationDiscIdStep {
    Reading,
    Absent,
    /// A CUE over audio sampled at a rate no CD plays at.
    NotCdAudio,
    /// One row per disc ID, in the order they were read.
    Read {
        discs: Vec<AutomationDiscIdRow>,
    },
}

/// Mirrors bae-identify's `DiscIdRow`.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct AutomationDiscIdRow {
    pub disc_id: String,
    pub lookup: AutomationLookupState,
}

/// Mirrors bae-identify's `BarcodeStepView`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub(crate) enum AutomationBarcodeStep {
    Absent,
    NoCodes,
    Rows { scanning: bool, rows: Vec<AutomationSignalValueRow> },
}

/// Mirrors bae-identify's `IsrcStepView`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub(crate) enum AutomationIsrcStep {
    Reading,
    Absent,
    Read { shown: String, more_count: u32, isrcs: Vec<String>, lookup: AutomationLookupState },
}

/// Mirrors bae-identify's `CatalogCandidateView`.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct AutomationCatalogCandidate {
    pub value: String,
}

/// Mirrors bae-identify's `CatalogStepView`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub(crate) enum AutomationCatalogStep {
    NoneFound,
    Numbers {
        scanning: bool,
        rows: Vec<AutomationSignalValueRow>,
        candidates: Vec<AutomationCatalogCandidate>,
        candidate_count: u32,
    },
}

/// Mirrors bae-identify's `SearchStepView`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub(crate) enum AutomationSearchStep {
    NotNeeded,
    Waiting { album: String, artist: String },
    Searched { album: String, artist: String, cells: Vec<AutomationProviderCell> },
}

/// Mirrors bae-identify's `IdentifyRunView`.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct AutomationIdentifyRun {
    pub providers: Vec<AutomationLookupCatalog>,
    pub disc_id: AutomationDiscIdStep,
    pub barcode: AutomationBarcodeStep,
    pub catalog: AutomationCatalogStep,
    pub isrc: AutomationIsrcStep,
    pub search: AutomationSearchStep,
    /// The image of the artwork being read, while a run reads one.
    pub artwork_image: Option<AutomationArtworkImageNumber>,
}

/// Mirrors bae-identify's `ArtworkImageNumber`.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct AutomationArtworkImageNumber {
    pub position: u32,
    pub total: u32,
}

/// Mirrors bae-identify's `RowAgreements`.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct AutomationAgreements {
    pub disc_id: bool,
    pub barcode: bool,
    pub catalog: bool,
    pub label: bool,
    pub year: bool,
    pub country: bool,
    pub title: bool,
    pub artist: bool,
    /// The note of each of the row's records the folder names it by, each
    /// naming its catalogs where the notes differ.
    pub notes: Vec<AutomationNote>,
}

/// A note of a pressing's record, with the catalogs that state it where the
/// pressing's records state different notes.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct AutomationNote {
    pub note: String,
    pub catalogs: Vec<AutomationLookupCatalog>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub(crate) enum AutomationIdentifyFailure {
    DiscId { failure: AutomationLookupFailure },
    Barcode { source: AutomationCatalog, failure: AutomationLookupFailure },
    Catalog { source: AutomationCatalog, failure: AutomationLookupFailure },
    Search { source: AutomationCatalog, failure: AutomationLookupFailure },
    Isrc { failure: AutomationLookupFailure },
    Pressing { source: AutomationCatalog, failure: AutomationLookupFailure },
    Album { source: AutomationCatalog, failure: AutomationLookupFailure },
}

/// Why the cover of the picked pressing could not be fetched. Mirrors
/// bae-identify's `CoverFailure`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub(crate) enum AutomationCoverFailure {
    Lookup { source: AutomationCatalog, failure: AutomationLookupFailure },
    Other { error: AutomationError },
}

/// Mirrors bae-identify's `IdentifyStateView`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub(crate) enum AutomationIdentifyState {
    Idle,
    /// Lookups in flight, with the matches the answers so far combine to.
    Triangulating {
        run: AutomationIdentifyRun,
        groups: Vec<AutomationReleaseGroup>,
        library_statuses: Vec<AutomationLibraryStatus>,
        narrowed_out_count: u32,
    },
    /// A settled state carries the run it settled as, or none when there was
    /// nothing to lay out.
    Found {
        run: Option<AutomationIdentifyRun>,
        groups: Vec<AutomationReleaseGroup>,
        library_statuses: Vec<AutomationLibraryStatus>,
        track_count: u32,
        narrowed_out_count: u32,
        /// Why the verdict picks none of its releases, when a check against
        /// the folder failed.
        folder_check: Option<AutomationFolderCheck>,
        /// The release the verdict picks without a person; `None` when it
        /// picks none.
        unattended_pick: Option<String>,
        /// Whether the offered rows are several pressings of one album, which
        /// the folder can be linked to with its pressing unknown.
        offers_shared_album: bool,
        /// Why the cover of the picked pressing could not be fetched; `None`
        /// when nothing failed.
        cover_failure: Option<AutomationCoverFailure>,
    },
    NotFoundAnywhere {
        run: Option<AutomationIdentifyRun>,
    },
    ManualOnly {
        track_count: u32,
        run: Option<AutomationIdentifyRun>,
    },
    /// bae broke on its own side and the run ended there.
    Error {
        failure: AutomationInternalFailure,
    },
    /// A lookup failed, with whatever the lookups that answered still found.
    Failed {
        run: Option<AutomationIdentifyRun>,
        /// The failures no cell of `run` shows; a failure a cell shows is
        /// in that cell.
        failure_lines: Vec<AutomationIdentifyFailure>,
        groups: Vec<AutomationReleaseGroup>,
        library_statuses: Vec<AutomationLibraryStatus>,
        narrowed_out_count: u32,
        /// Whether the offered rows are several pressings of one album, as for
        /// `Found`.
        offers_shared_album: bool,
    },
}
