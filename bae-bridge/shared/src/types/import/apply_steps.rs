use super::super::{BridgeCatalog, BridgeMessage, BridgeMessageArg, MUSICBRAINZ_BUSY_KEY};

/// A network read an apply of a catalog release waits on: an import pick or
/// the release editor's. Mirrors `bae_import::CatalogApplyStep`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCatalogApplyStep {
    /// Reading a release's documents from its catalog.
    ReadingRelease { catalog: BridgeCatalog },
    /// Fetching the cover the release is read with from the Cover Art
    /// Archive.
    FetchingCover,
    /// Reading a release while MusicBrainz turns everyone away and keeps one
    /// of the read's calls waiting.
    MusicBrainzBusy,
}

impl BridgeCatalogApplyStep {
    pub fn from_core(step: bae_import::CatalogApplyStep) -> Self {
        use bae_import::CatalogApplyStep as S;
        match step {
            S::ReadingRelease(catalog) => {
                Self::ReadingRelease { catalog: BridgeCatalog::from_core(catalog) }
            }
            S::FetchingCover => Self::FetchingCover,
            S::MusicBrainzBusy => Self::MusicBrainzBusy,
        }
    }
}

/// The line an apply shows while it waits on `step`: the release's read,
/// naming its catalog, the cover's fetch, or that MusicBrainz is busy.
#[uniffi::export]
pub fn bridge_catalog_apply_step_line(step: BridgeCatalogApplyStep) -> BridgeMessage {
    let (key, args) = match step {
        BridgeCatalogApplyStep::ReadingRelease { catalog } => (
            "core.import.apply_step.reading_release",
            vec![BridgeMessageArg::new("catalog", catalog.name().to_string())],
        ),
        BridgeCatalogApplyStep::FetchingCover => {
            ("core.import.apply_step.fetching_cover", Vec::new())
        }
        BridgeCatalogApplyStep::MusicBrainzBusy => (MUSICBRAINZ_BUSY_KEY, Vec::new()),
    };
    BridgeMessage { key: key.to_string(), args }
}
