use super::*;

/// A format a save preset saves as: core's `SaveFormat`. A preset's codec is
/// one format at its own settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, uniffi::Enum)]
pub enum BridgeSaveFormat {
    Flac,
    Mp3,
    Aac,
    OpusOgg,
    Wav,
    Aiff,
}

mirror_enum! {
    BridgeSaveFormat = bae_preferences::SaveFormat,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    variants: { Flac, Mp3, Aac, OpusOgg, Wav, Aiff },
}

/// Every format a preset can save as, in the order a format picker offers
/// them, in the groups it sets apart: the lossless formats, then the lossy
/// ones.
#[uniffi::export]
pub fn bridge_save_format_groups() -> Vec<Vec<BridgeSaveFormat>> {
    bae_preferences::SaveFormat::groups()
        .into_iter()
        .map(|group| group.into_iter().map(BridgeSaveFormat::from_core).collect())
        .collect()
}

/// The codec a preset of `format` starts at.
#[uniffi::export]
pub fn bridge_save_format_default_codec(format: BridgeSaveFormat) -> BridgeSaveCodec {
    BridgeSaveCodec::from_core(&format.into_core().default_codec())
}

/// The bitrates a lossy `format` saves at, lowest first; `None` for a
/// lossless one, which has a bit depth instead.
#[uniffi::export]
pub fn bridge_save_format_bitrates_kbps(format: BridgeSaveFormat) -> Option<Vec<u32>> {
    format.into_core().bitrates_kbps().map(<[u32]>::to_vec)
}

/// The name of `format`, a proper noun shown as-is in every locale.
#[uniffi::export]
pub fn bridge_save_format_name(format: BridgeSaveFormat) -> String {
    format.into_core().name().to_string()
}

/// How this device saves, as its settings show it.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeSaving {
    pub save_presets: Vec<BridgeSavePreset>,
    pub can_delete_save_preset: bool,
    pub filename_pattern: BridgeSaveFilenamePattern,
    pub folder_pattern: BridgeSaveFolderPattern,
    pub last_save_preset: BridgeSavePreset,
}

/// How adding or changing one save preset ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSavePresetWrite {
    Saved,
    /// Another preset has the name, and two never share one; the write
    /// changes no preset.
    NameTaken,
}

impl BridgeSavePresetWrite {
    /// Returns `NameTaken` when another preset already has the name, and
    /// returns any other failure as a `BridgeError`.
    pub(crate) fn of(
        written: Result<(), bae_preferences::PreferencesError>,
    ) -> Result<Self, BridgeError> {
        match written {
            Ok(()) => Ok(Self::Saved),
            Err(bae_preferences::PreferencesError::NameTaken(_)) => Ok(Self::NameTaken),
            Err(error) => Err(error.into()),
        }
    }
}

/// The extension of the files `codec` writes, without its dot.
#[uniffi::export]
pub fn bridge_save_codec_extension(codec: &BridgeSaveCodec) -> String {
    codec.clone().into_core().extension().to_string()
}

/// The format `codec` saves as.
#[uniffi::export]
pub fn bridge_save_codec_format(codec: &BridgeSaveCodec) -> BridgeSaveFormat {
    BridgeSaveFormat::from_core(codec.clone().into_core().format())
}

#[cfg(test)]
#[path = "save_format_tests.rs"]
mod tests;
