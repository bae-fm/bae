use super::super::*;

mirror_enum! {
    BridgeAudioFile = bae_import::AudioFile,
    from_core: pub fn,
    into_core: pub fn,
    variants: {
        Standalone { file_id },
        SheetSlice { file_id, sheet_id, index },
    },
}

mirror_struct! {
    BridgeMediumSide = bae_types::mediums::MediumSide,
    from_core: pub fn,
    into_core: pub fn,
    fields: { medium, side },
}

impl BridgeSheetPlace {
    pub fn into_core(self) -> bae_import::folder_scanner::SheetPlace {
        use bae_import::folder_scanner::SheetPlace;
        match self {
            Self::On { side } => SheetPlace::On(side.into_core()),
            Self::Ignored => SheetPlace::Ignored,
        }
    }
}
