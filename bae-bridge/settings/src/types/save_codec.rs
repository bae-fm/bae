use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSaveBitDepth {
    SameAsSource,
    Bits16,
}

/// A lossless codec's bit depth or a lossy one's bitrate: core's
/// `SaveQuality`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSaveQuality {
    BitDepth { bit_depth: BridgeSaveBitDepth },
    BitrateKbps { bitrate_kbps: u32 },
}

/// A value a file name pattern fills in from the track being saved. Mirror of
/// bae-preferences' `SaveFilenameValue`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSaveFilenameValue {
    Title,
    Artist,
    Album,
    /// The year the album first came out.
    AlbumYear,
    /// The year this release came out, else the album's.
    ReleaseYear,
    TrackNumber,
    DiscNumber,
    TrackTotal,
}

/// A value the folder name pattern of a release save fills in from the
/// release. Mirror of bae-preferences' `SaveFolderValue`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSaveFolderValue {
    Artist,
    Album,
    /// The year the album first came out.
    AlbumYear,
    /// The year this release came out, else the album's.
    ReleaseYear,
    Label,
    CatalogNumber,
}

/// One piece of the file name pattern: a value the save fills in, or text the
/// person typed, kept as typed. Mirror of bae-preferences' `NamePiece`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSaveFilenamePiece {
    Value { value: BridgeSaveFilenameValue },
    Text { text: String },
}

/// One piece of the folder name pattern, like [`BridgeSaveFilenamePiece`].
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSaveFolderPiece {
    Value { value: BridgeSaveFolderValue },
    Text { text: String },
}

/// Why a name pattern can't make a name, as core's validation answers.
/// Mirror of bae-preferences' `NamePatternError`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeNamePatternError {
    /// The pattern has no pieces.
    Empty,
    /// The first piece is typed text starting with ".".
    StartsWithDot,
    /// Typed text holds this character, which a name can't have.
    ForbiddenCharacter { character: String },
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSaveCodec {
    Flac { bit_depth: BridgeSaveBitDepth },
    Mp3 { bitrate_kbps: u32 },
    Aac { bitrate_kbps: u32 },
    OpusOgg { bitrate_kbps: u32 },
    Wav { bit_depth: BridgeSaveBitDepth },
    Aiff { bit_depth: BridgeSaveBitDepth },
}

/// A metadata source's switch failed on its preference or on the searches it
/// closes, each crossing as that error does.
impl From<crate::MetadataSourceSwitchError> for BridgeError {
    fn from(error: crate::MetadataSourceSwitchError) -> Self {
        match error {
            crate::MetadataSourceSwitchError::Preference(error) => error.into(),
            crate::MetadataSourceSwitchError::Searches(error) => error.into(),
        }
    }
}
