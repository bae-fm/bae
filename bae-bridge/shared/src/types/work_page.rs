//! The page that a work's row opens.

/// The page of a work: the library's, or for a work it lacks the one that shows what
/// MusicBrainz says of it.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeWorkPage {
    /// The page of a work the library holds.
    Held { work_id: String },
    /// The page of a work the library lacks, by its MusicBrainz id.
    Lacked { work_key: String },
}
