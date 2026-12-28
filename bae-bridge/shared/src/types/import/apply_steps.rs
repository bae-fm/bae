use super::super::{BridgeCatalog, BridgeMessage, BridgeMessageArg};

/// The key of the words that each wait on a MusicBrainz that turns everyone
/// away says, an import's preparation and an apply's read included.
pub const MUSICBRAINZ_BUSY_KEY: &str = "core.import.prepare.musicbrainz_busy";

/// A network read an apply of a catalog release waits on: an import pick or
/// the release editor's. Mirrors `bae_import::CatalogApplyStep`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCatalogApplyStep {
    /// Reading a release's documents from its catalog.
    ReadingRelease { catalog: BridgeCatalog },
    /// Fetching the cover the release is read with from the catalog that
    /// offers it.
    FetchingCover { catalog: BridgeCatalog },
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
            S::FetchingCover(catalog) => {
                Self::FetchingCover { catalog: BridgeCatalog::from_core(catalog) }
            }
            S::MusicBrainzBusy => Self::MusicBrainzBusy,
        }
    }
}

/// The line an apply shows while it waits on `step`: the read, naming its
/// catalog, or that MusicBrainz is busy.
#[uniffi::export]
pub fn bridge_catalog_apply_step_line(step: BridgeCatalogApplyStep) -> BridgeMessage {
    let (key, catalog) = match step {
        BridgeCatalogApplyStep::ReadingRelease { catalog } => {
            ("core.import.apply_step.reading_release", catalog)
        }
        BridgeCatalogApplyStep::FetchingCover { catalog } => {
            ("core.import.apply_step.fetching_cover", catalog)
        }
        BridgeCatalogApplyStep::MusicBrainzBusy => {
            return BridgeMessage { key: MUSICBRAINZ_BUSY_KEY.to_string(), args: Vec::new() };
        }
    };
    BridgeMessage {
        key: key.to_string(),
        args: vec![BridgeMessageArg::new("catalog", catalog.name().to_string())],
    }
}
