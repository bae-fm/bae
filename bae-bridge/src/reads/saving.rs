//! How this device saves, as the Saving settings, the format editor and the
//! save panel show it.

use crate::types::{
    BridgeNamePatternError, BridgeSaveCodec, BridgeSaveFilenamePiece, BridgeSaveFolderPiece,
};
use bae_preferences::fragments::{NameTokenColumns, SavePresetColumns};
use bae_store::{DbError, Store};

// A save preset as the settings list it.
coven::fragment!(
    ShownSavePreset { bitrate_kbps: Option<u32>, preset_position: sql }
    record BridgeSavePreset {
        id,
        name,
        codec: crate::types::BridgeSaveCodec =
            crate::reads::saving::codec(codec, bit_depth, bitrate_kbps)?,
    },
    r#"
    SELECT preset.id, preset.name, preset.codec, preset.bit_depth, preset.bitrate_kbps,
        preset.position AS preset_position
    FROM @bae_preferences::fragments::SavePresetRows AS preset
"#
);

// The save presets, the name patterns and the preset the last save used.
coven::read!(
    SavingShown {
        save_presets: json<Vec<bae_preferences::fragments::SavePresetColumns>>,
        filename_tokens: json<Vec<bae_preferences::fragments::NameTokenColumns>>,
        folder_tokens: json<Vec<bae_preferences::fragments::NameTokenColumns>>,
    }
    record Option<BridgeSaving> {
        save_presets: Vec<crate::types::BridgeSavePreset> =
            crate::reads::saving::presets(save_presets)?,
        filename_pieces: Vec<crate::types::BridgeSaveFilenamePiece> =
            crate::reads::saving::filename_pieces(filename_tokens)?,
        filename_pattern_error: Option<crate::types::BridgeNamePatternError> =
            crate::reads::saving::pattern_error(filename_pattern_error, filename_pattern_character)?,
        folder_pieces: Vec<crate::types::BridgeSaveFolderPiece> =
            crate::reads::saving::folder_pieces(folder_tokens)?,
        folder_pattern_error: Option<crate::types::BridgeNamePatternError> =
            crate::reads::saving::pattern_error(folder_pattern_error, folder_pattern_character)?,
        last_save_preset = last_used,
    },
    r#"
    SELECT presets.save_presets, patterns.filename_tokens, patterns.folder_tokens,
        stored.filename_pattern_error, stored.filename_pattern_character,
        stored.folder_pattern_error, stored.folder_pattern_character, last_used.*
    FROM @bae_preferences::fragments::StoredSavePresets AS presets
    JOIN @bae_preferences::fragments::StoredNamePatterns AS patterns ON 1
    JOIN @bae_preferences::fragments::StoredPreferences AS stored ON 1
    JOIN @crate::reads::saving::ShownSavePreset AS last_used
      ON last_used.id = stored.last_save_preset
"#
);

// The preset `id`, no row once no preset has the id.
coven::read!(
    SavePresetShown(id: String) { bitrate_kbps: Option<u32> }
    record Option<BridgeSavePreset> {
        id,
        name,
        codec: crate::types::BridgeSaveCodec =
            crate::reads::saving::codec(codec, bit_depth, bitrate_kbps)?,
    },
    r#"
    SELECT preset.id, preset.name, preset.codec, preset.bit_depth, preset.bitrate_kbps
    FROM @bae_preferences::fragments::SavePresetRows AS preset
    WHERE preset.id = :id
"#
);

// Every save preset, with whether a save panel shows it as chosen when the
// person has selected `selected`: that preset while a row holds it, else the
// one the last save used.
coven::read!(
    SaveChoiceShown(selected: String) { chosen: bool }
    record Vec<BridgeSaveChoiceRow> { preset, chosen },
    r#"
    SELECT preset.*,
        preset.id = COALESCE(
            (SELECT held.id FROM @bae_preferences::fragments::SavePresetRows AS held
             WHERE held.id = :selected),
            (SELECT stored.last_save_preset
             FROM @bae_preferences::fragments::StoredPreferences AS stored)) AS chosen
    FROM @crate::reads::saving::ShownSavePreset AS preset
    ORDER BY preset.preset_position
"#
);

pub(crate) fn codec(
    codec: String,
    bit_depth: Option<String>,
    bitrate_kbps: Option<u32>,
) -> Result<BridgeSaveCodec, DbError> {
    let codec = bae_preferences::stored_codec(&codec, bit_depth.as_deref(), bitrate_kbps)?;
    Ok(BridgeSaveCodec::from_core(&codec))
}

pub(crate) fn presets(columns: Vec<SavePresetColumns>) -> Result<Vec<BridgeSavePreset>, DbError> {
    columns.into_iter().map(|columns| Ok(BridgeSavePreset::from_core(&columns.preset()?))).collect()
}

pub(crate) fn filename_pieces(
    tokens: Vec<NameTokenColumns>,
) -> Result<Vec<BridgeSaveFilenamePiece>, DbError> {
    let pattern = bae_preferences::stored_filename_pattern(tokens)?;
    Ok(pattern.pieces().iter().map(BridgeSaveFilenamePiece::from_core).collect())
}

pub(crate) fn folder_pieces(
    tokens: Vec<NameTokenColumns>,
) -> Result<Vec<BridgeSaveFolderPiece>, DbError> {
    let pattern = bae_preferences::stored_folder_pattern(tokens)?;
    Ok(pattern.pieces().iter().map(BridgeSaveFolderPiece::from_core).collect())
}

pub(crate) fn pattern_error(
    kind: Option<String>,
    character: Option<String>,
) -> Result<Option<BridgeNamePatternError>, DbError> {
    let error =
        bae_preferences::NamePatternError::from_stored(kind.as_deref(), character.as_deref())?;
    Ok(error.map(BridgeNamePatternError::from_core))
}

/// The one row of how this device saves.
fn saving_of(rows: Vec<SavingShownRow>) -> Result<crate::types::BridgeSaving, DbError> {
    SavingShownRow::records(rows)?
        .ok_or_else(|| DbError::unreadable("how this device saves", "no row"))
}

/// How this device saves, as stored now.
pub async fn saving(store: &Store) -> Result<crate::types::BridgeSaving, DbError> {
    store.read(|sql| saving_of(bae_store::statement_rows(&sql, &SavingShownParams {})?)).await
}

/// Follow [`saving`]: the first value at once, then one after each write that
/// changes it.
pub fn subscribe_saving(store: &Store) -> coven::LiveQuery<crate::types::BridgeSaving, DbError> {
    store.subscribe(SavingShownParams {}).process(saving_of)
}

/// Follow the save preset `id`: the first value at once, then one after each
/// write that changes it; none once no preset has the id.
pub fn subscribe_save_preset(
    store: &Store,
    id: String,
) -> coven::LiveQuery<Option<BridgeSavePreset>, DbError> {
    store
        .subscribe(SavePresetShownParams { id })
        .process(|rows| Ok(SavePresetShownRow::records(rows)?))
}

/// Follow the save formats in the order a save panel's menu lists them, with
/// the one the panel shows chosen when the person has selected the format
/// `selected`: that format while a row holds it, else the format the last
/// save used. The selection changes in place through the query's request, so
/// a selection that no row holds yet shows the last used format as chosen
/// until the row exists.
pub fn subscribe_save_choice(
    store: &Store,
    selected: String,
) -> coven::ReconfigurableLiveQuery<String, Vec<crate::types::BridgeSaveChoiceRow>, DbError> {
    store
        .subscribe_reconfigurable(selected, |selected| {
            Ok(SaveChoiceShownParams { selected: selected.clone() })
        })
        .process(|_, rows| Ok(SaveChoiceShownRow::records(rows)?))
}

#[cfg(test)]
#[path = "saving_tests.rs"]
mod tests;
