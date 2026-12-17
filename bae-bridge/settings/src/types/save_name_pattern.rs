use super::{
    BridgeNamePatternError, BridgeSaveFilenamePiece, BridgeSaveFilenameValue,
    BridgeSaveFolderPiece, BridgeSaveFolderValue,
};
use bae_preferences::{NamePatternError, NamePiece, SaveFilenameValue, SaveFolderValue};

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
    pub(crate) fn shown(
        pieces: &[NamePiece<SaveFilenameValue>],
        error: Option<NamePatternError>,
        extension: &str,
    ) -> Self {
        use SaveFilenameValue::*;
        let values =
            [TrackNumber, Title, Artist, Album, AlbumYear, ReleaseYear, DiscNumber, TrackTotal];
        Self {
            pieces: pieces.iter().map(BridgeSaveFilenamePiece::from_core).collect(),
            note: note(pieces, error, filename_sample, Some(extension)),
            add_values: add_values(pieces, values, BridgeSaveFilenameValue::from_core),
        }
    }
}

impl BridgeSaveFolderPattern {
    pub(crate) fn shown(
        pieces: &[NamePiece<SaveFolderValue>],
        error: Option<NamePatternError>,
    ) -> Self {
        use SaveFolderValue::*;
        let values = [Artist, Album, AlbumYear, ReleaseYear, Label, CatalogNumber];
        Self {
            pieces: pieces.iter().map(BridgeSaveFolderPiece::from_core).collect(),
            note: note(pieces, error, folder_sample, None),
            add_values: add_values(pieces, values, BridgeSaveFolderValue::from_core),
        }
    }
}

fn add_values<Value: Copy + PartialEq, BridgeValue, const N: usize>(
    pieces: &[NamePiece<Value>],
    values: [Value; N],
    to_bridge: impl Fn(Value) -> BridgeValue,
) -> Option<Vec<BridgeValue>> {
    let choices: Vec<_> = values
        .into_iter()
        .filter(|value| {
            !pieces.iter().any(|piece| matches!(piece, NamePiece::Value(used) if used == value))
        })
        .map(to_bridge)
        .collect();
    (!choices.is_empty()).then_some(choices)
}

fn note<Value: Copy>(
    pieces: &[NamePiece<Value>],
    error: Option<NamePatternError>,
    sample: impl Fn(Value) -> BridgeSaveNamePreviewPart,
    extension: Option<&str>,
) -> BridgeSaveNameNote {
    if let Some(error) = error {
        return BridgeSaveNameNote::Invalid { error: BridgeNamePatternError::from_core(error) };
    }
    let mut parts: Vec<_> = pieces
        .iter()
        .map(|piece| match piece {
            NamePiece::Value(value) => sample(*value),
            NamePiece::Text(text) => BridgeSaveNamePreviewPart::Text { text: text.clone() },
        })
        .collect();
    if let Some(extension) = extension {
        parts.push(BridgeSaveNamePreviewPart::Text { text: format!(".{extension}") });
    }
    BridgeSaveNameNote::Preview { parts }
}

const SAMPLE_ALBUM_YEAR: &str = "1992";
const SAMPLE_RELEASE_YEAR: &str = "2020";

fn filename_sample(value: SaveFilenameValue) -> BridgeSaveNamePreviewPart {
    use BridgeSaveNamePreviewPart::*;
    match value {
        SaveFilenameValue::Title => TrackTitle,
        SaveFilenameValue::Artist => ArtistName,
        SaveFilenameValue::Album => AlbumTitle,
        SaveFilenameValue::AlbumYear => Text { text: SAMPLE_ALBUM_YEAR.into() },
        SaveFilenameValue::ReleaseYear => Text { text: SAMPLE_RELEASE_YEAR.into() },
        SaveFilenameValue::TrackNumber => Text { text: "04".into() },
        SaveFilenameValue::DiscNumber => Text { text: "1".into() },
        SaveFilenameValue::TrackTotal => Text { text: "12".into() },
    }
}

fn folder_sample(value: SaveFolderValue) -> BridgeSaveNamePreviewPart {
    use BridgeSaveNamePreviewPart::*;
    match value {
        SaveFolderValue::Artist => ArtistName,
        SaveFolderValue::Album => AlbumTitle,
        SaveFolderValue::AlbumYear => Text { text: SAMPLE_ALBUM_YEAR.into() },
        SaveFolderValue::ReleaseYear => Text { text: SAMPLE_RELEASE_YEAR.into() },
        SaveFolderValue::Label => LabelName,
        SaveFolderValue::CatalogNumber => Text { text: "HR-1042".into() },
    }
}
