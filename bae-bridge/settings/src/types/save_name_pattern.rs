use super::{
    BridgeNamePatternError, BridgeSaveFilenamePiece, BridgeSaveFilenameValue,
    BridgeSaveFolderPiece, BridgeSaveFolderValue,
};
use bae_preferences::{
    NamePatternError, SaveFilenameValue, SaveFolderValue, SaveNamePatternDetails,
    SaveNamePreviewPart,
};

/// The file name field's saved pattern, helper line and Add options.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSaveFilenamePattern {
    pub pieces: Vec<BridgeSaveFilenamePiece>,
    pub note: BridgeSaveNameNote,
    pub add_values: Option<Vec<BridgeSaveFilenameValue>>,
}

/// The folder name field's saved pattern, helper line and Add options.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSaveFolderPattern {
    pub pieces: Vec<BridgeSaveFolderPiece>,
    pub note: BridgeSaveNameNote,
    pub add_values: Option<Vec<BridgeSaveFolderValue>>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSaveNameNote {
    Preview { parts: Vec<BridgeSaveNamePreviewPart> },
    Invalid { error: BridgeNamePatternError },
}

/// A literal or a sample name the app translates in the preview.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSaveNamePreviewPart {
    Text { text: String },
    TrackTitle,
    ArtistName,
    AlbumTitle,
    LabelName,
}

impl BridgeSaveFilenamePattern {
    pub(crate) fn from_core(details: SaveNamePatternDetails<SaveFilenameValue>) -> Self {
        Self {
            pieces: details
                .pattern
                .pieces()
                .iter()
                .map(BridgeSaveFilenamePiece::from_core)
                .collect(),
            note: BridgeSaveNameNote::from_core(details.preview),
            add_values: mirror_from!(details.add_values, (opt each BridgeSaveFilenameValue)),
        }
    }
}

impl BridgeSaveFolderPattern {
    pub(crate) fn from_core(details: SaveNamePatternDetails<SaveFolderValue>) -> Self {
        Self {
            pieces: details.pattern.pieces().iter().map(BridgeSaveFolderPiece::from_core).collect(),
            note: BridgeSaveNameNote::from_core(details.preview),
            add_values: mirror_from!(details.add_values, (opt each BridgeSaveFolderValue)),
        }
    }
}

impl BridgeSaveNameNote {
    fn from_core(preview: Result<Vec<SaveNamePreviewPart>, NamePatternError>) -> Self {
        match preview {
            Ok(parts) => {
                Self::Preview { parts: mirror_from!(parts, (each BridgeSaveNamePreviewPart)) }
            }
            Err(error) => Self::Invalid { error: BridgeNamePatternError::from_core(error) },
        }
    }
}

mirror_enum! {
    BridgeSaveNamePreviewPart = SaveNamePreviewPart,
    from_core: fn,
    variants: { Text(text), TrackTitle, ArtistName, AlbumTitle, LabelName },
}
