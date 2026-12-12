#[cfg(desktop)]
use crate::types::BridgeOutputKind;
use crate::types::{
    BridgeImportDestination, BridgeLookupCatalog, BridgeLookupCatalogSetting,
    BridgeNamePatternError, BridgeSaveBitDepth, BridgeSaveCodec, BridgeSaveFilenamePiece,
    BridgeSaveFilenameValue, BridgeSaveFolderPiece, BridgeSaveFolderValue, BridgeSavePreset,
    BridgeSourceAvailability,
};

mirror_enum! {
    BridgeImportDestination = bae_preferences::ImportDestination,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    variants: { ThisDevice, Cloud },
}

mirror_enum! {
    BridgeSourceAvailability = bae_preferences::SourceAvailability,
    from_core: pub(crate) fn,
    variants: { On, Off, NotConfigured },
}

impl BridgeLookupCatalogSetting {
    pub(crate) fn from_core(entry: bae_preferences::LookupCatalogSetting) -> Self {
        let bae_preferences::LookupCatalogSetting { availability, can_change } = entry;
        let bae_preferences::CatalogAvailability { catalog, state } = availability;
        Self {
            catalog: BridgeLookupCatalog::from_core(catalog),
            availability: BridgeSourceAvailability::from_core(state),
            can_change,
        }
    }
}

mirror_enum! {
    BridgeSaveBitDepth = bae_preferences::SaveBitDepth,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    variants: { SameAsSource, Bits16 },
}

impl BridgeSaveCodec {
    pub(crate) fn from_core(codec: &bae_preferences::SaveCodec) -> Self {
        match codec {
            bae_preferences::SaveCodec::Flac { bit_depth } => {
                BridgeSaveCodec::Flac { bit_depth: BridgeSaveBitDepth::from_core(*bit_depth) }
            }
            bae_preferences::SaveCodec::Mp3 { bitrate_kbps } => {
                BridgeSaveCodec::Mp3 { bitrate_kbps: *bitrate_kbps }
            }
            bae_preferences::SaveCodec::Aac { bitrate_kbps } => {
                BridgeSaveCodec::Aac { bitrate_kbps: *bitrate_kbps }
            }
            bae_preferences::SaveCodec::OpusOgg { bitrate_kbps } => {
                BridgeSaveCodec::OpusOgg { bitrate_kbps: *bitrate_kbps }
            }
            bae_preferences::SaveCodec::Wav { bit_depth } => {
                BridgeSaveCodec::Wav { bit_depth: BridgeSaveBitDepth::from_core(*bit_depth) }
            }
            bae_preferences::SaveCodec::Aiff { bit_depth } => {
                BridgeSaveCodec::Aiff { bit_depth: BridgeSaveBitDepth::from_core(*bit_depth) }
            }
        }
    }

    pub(crate) fn into_core(self) -> bae_preferences::SaveCodec {
        match self {
            BridgeSaveCodec::Flac { bit_depth } => {
                bae_preferences::SaveCodec::Flac { bit_depth: bit_depth.into_core() }
            }
            BridgeSaveCodec::Mp3 { bitrate_kbps } => {
                bae_preferences::SaveCodec::Mp3 { bitrate_kbps }
            }
            BridgeSaveCodec::Aac { bitrate_kbps } => {
                bae_preferences::SaveCodec::Aac { bitrate_kbps }
            }
            BridgeSaveCodec::OpusOgg { bitrate_kbps } => {
                bae_preferences::SaveCodec::OpusOgg { bitrate_kbps }
            }
            BridgeSaveCodec::Wav { bit_depth } => {
                bae_preferences::SaveCodec::Wav { bit_depth: bit_depth.into_core() }
            }
            BridgeSaveCodec::Aiff { bit_depth } => {
                bae_preferences::SaveCodec::Aiff { bit_depth: bit_depth.into_core() }
            }
        }
    }
}

mirror_enum! {
    BridgeSaveFolderValue = bae_preferences::SaveFolderValue,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    variants: { Artist, Album, AlbumYear, ReleaseYear, Label, CatalogNumber },
}

mirror_enum! {
    BridgeSaveFilenameValue = bae_preferences::SaveFilenameValue,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    variants: { Title, Artist, Album, AlbumYear, ReleaseYear, TrackNumber, DiscNumber, TrackTotal },
}

impl BridgeSaveFilenamePiece {
    pub(crate) fn from_core(
        piece: &bae_preferences::NamePiece<bae_preferences::SaveFilenameValue>,
    ) -> Self {
        match piece {
            bae_preferences::NamePiece::Value(value) => {
                Self::Value { value: BridgeSaveFilenameValue::from_core(*value) }
            }
            bae_preferences::NamePiece::Text(text) => Self::Text { text: text.clone() },
        }
    }

    pub(crate) fn into_core(
        self,
    ) -> bae_preferences::NamePiece<bae_preferences::SaveFilenameValue> {
        match self {
            Self::Value { value } => bae_preferences::NamePiece::Value(value.into_core()),
            Self::Text { text } => bae_preferences::NamePiece::Text(text),
        }
    }
}

impl BridgeSaveFolderPiece {
    pub(crate) fn from_core(
        piece: &bae_preferences::NamePiece<bae_preferences::SaveFolderValue>,
    ) -> Self {
        match piece {
            bae_preferences::NamePiece::Value(value) => {
                Self::Value { value: BridgeSaveFolderValue::from_core(*value) }
            }
            bae_preferences::NamePiece::Text(text) => Self::Text { text: text.clone() },
        }
    }

    pub(crate) fn into_core(self) -> bae_preferences::NamePiece<bae_preferences::SaveFolderValue> {
        match self {
            Self::Value { value } => bae_preferences::NamePiece::Value(value.into_core()),
            Self::Text { text } => bae_preferences::NamePiece::Text(text),
        }
    }
}

impl BridgeNamePatternError {
    pub(crate) fn from_core(error: bae_preferences::NamePatternError) -> Self {
        match error {
            bae_preferences::NamePatternError::Empty => Self::Empty,
            bae_preferences::NamePatternError::StartsWithDot => Self::StartsWithDot,
            bae_preferences::NamePatternError::ForbiddenCharacter(character) => {
                Self::ForbiddenCharacter { character: character.to_string() }
            }
        }
    }
}

// The output queue and its bridge functions are desktop-only (handle.rs gates
// them off ios/android), so this conversion's one consumer is too.
#[cfg(desktop)]
impl BridgeOutputKind {
    /// Display-only: a save carries its preset's resolved name, not an id — the
    /// queue row never dereferences a preset. No `into_core`; enqueue takes a
    /// preset id directly.
    pub(crate) fn from_core(kind: &bae_transfers::OutputKind) -> Self {
        match kind {
            bae_transfers::OutputKind::Export => BridgeOutputKind::Export,
            bae_transfers::OutputKind::Save { preset, .. } => {
                BridgeOutputKind::Save { preset_name: preset.name.clone() }
            }
        }
    }
}

impl BridgeSavePreset {
    pub(crate) fn from_core(preset: &bae_preferences::SavePreset) -> Self {
        let bae_preferences::SavePreset { id, name, codec } = preset;
        BridgeSavePreset {
            id: id.clone(),
            name: name.clone(),
            codec: BridgeSaveCodec::from_core(codec),
        }
    }

    pub(crate) fn into_core(self) -> bae_preferences::SavePreset {
        let BridgeSavePreset { id, name, codec } = self;
        bae_preferences::SavePreset { id, name, codec: codec.into_core() }
    }
}
