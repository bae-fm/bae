/// The text that shows a candidate key, as a log line names it: a folder's
/// escaped path (`coven::path_text`), or a grouping's or re-identify
/// session's key. It names nothing back to core.
#[cfg(desktop)]
#[uniffi::export]
pub fn bridge_candidate_key_text(candidate_key: Vec<u8>) -> String {
    bae_import::CandidateKey::from(candidate_key).to_string()
}

/// Every catalog, in the one order surfaces list them in.
///
/// A surface that names the catalogs describing something reads them in this
/// order, so the order is core's and no surface states it again.
#[cfg_attr(desktop, uniffi::export)]
pub fn bridge_catalogs() -> Vec<bae_bridge_shared::BridgeCatalog> {
    bae_catalogs::catalog::Catalog::ALL.map(bae_bridge_shared::BridgeCatalog::from_core).to_vec()
}

/// Phase-0 preparation step, mirroring bae-import's `PrepareStep`. The UI
/// localizes each variant via its catalog key (`bridge_prepare_step_key`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePrepareStep {
    Queued,
    ValidatingSourceFiles,
    LookingUpPeople,
}

impl BridgePrepareStep {
    pub(crate) fn loc_key(self) -> &'static str {
        match self {
            Self::Queued => "core.import.prepare.queued",
            Self::ValidatingSourceFiles => "core.import.prepare.validating_source_files",
            Self::LookingUpPeople => "core.import.prepare.looking_up_people",
        }
    }
}

/// Running phase, mirroring bae-import's `ImportPhase`. Localized via
/// `bridge_import_phase_key`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeImportPhase {
    ReadingFiles,
    MeasuringLoudness,
    Finalizing,
}

impl BridgeImportPhase {
    pub(crate) fn loc_key(self) -> &'static str {
        match self {
            Self::ReadingFiles => "core.import.phase.reading_files",
            Self::MeasuringLoudness => "core.import.phase.measuring_loudness",
            Self::Finalizing => "core.import.phase.finalizing",
        }
    }
}

/// Which step of an import is in progress, mirroring bae-import's `ImportStep`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeImportStep {
    Preparing { step: BridgePrepareStep },
    Running { phase: BridgeImportPhase },
}

mirror_enum! {
    #[cfg(desktop)]
    BridgePrepareStep = bae_import::PrepareStep,
    from_core: fn,
    variants: { Queued, ValidatingSourceFiles, LookingUpPeople },
}

mirror_enum! {
    #[cfg(desktop)]
    BridgeImportPhase = bae_import::ImportPhase,
    from_core: fn,
    variants: { ReadingFiles, MeasuringLoudness, Finalizing },
}

mirror_enum! {
    #[cfg(desktop)]
    BridgeImportStep = bae_import::ImportStep,
    from_core: pub(crate) fn,
    variants: {
        Preparing(step: (BridgePrepareStep)),
        Running(phase: (BridgeImportPhase)),
    },
}

/// Localization key for a prepare step — resolved by the UI against the `Core`
/// string table. One source for every platform.
#[uniffi::export]
pub fn bridge_prepare_step_key(step: BridgePrepareStep) -> String {
    step.loc_key().to_string()
}

/// Localization key for an import phase.
#[uniffi::export]
pub fn bridge_import_phase_key(phase: BridgeImportPhase) -> String {
    phase.loc_key().to_string()
}

/// What the library holds of one release: every album holding it or another
/// release of its album, those holding the release first.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeLibraryStatus {
    pub release_id: String,
    pub release_in_library: bool,
    pub album_in_library: bool,
    pub albums: Vec<BridgeLibraryAlbumMatch>,
}

/// One library album a release's records name.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeLibraryAlbumMatch {
    pub album_id: String,
    pub album_title: String,
    /// It holds a copy of the release itself.
    pub holds_release: bool,
}

#[cfg(desktop)]
impl BridgeLibraryStatus {
    pub(crate) fn from_core(status: bae_records::LibraryStatus) -> Self {
        Self {
            release_in_library: status.release_in_library(),
            album_in_library: status.album_in_library(),
            release_id: status.release_id,
            albums: status.albums.into_iter().map(BridgeLibraryAlbumMatch::from_core).collect(),
        }
    }
}

mirror_struct! {
    #[cfg(desktop)]
    BridgeLibraryAlbumMatch = bae_records::LibraryAlbumMatch,
    from_core: pub(crate) fn,
    fields: { album_id, album_title, holds_release },
}
