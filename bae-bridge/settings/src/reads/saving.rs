//! How this device saves, as the Saving settings, the format editor and the
//! save panel show it.

use crate::types::{
    BridgeSaveCodec, BridgeSaveFilenamePattern, BridgeSaveFolderPattern, BridgeSaving,
};
use bae_preferences::SavePreset;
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
    SavePresetShown(id: String)
    record Option<BridgeSavePreset> {
        id = preset.id,
        name = preset.name,
        codec: crate::types::BridgeSaveCodec = crate::reads::saving::codec(
            preset.codec, preset.bit_depth, preset.bitrate_kbps
        )?,
    },
    r#"
    SELECT preset.*
    FROM @crate::reads::saving::ShownSavePreset AS preset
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

/// The one row of how this device saves.
fn saving_of(rows: Vec<SavingShownRow>) -> Result<BridgeSaving, DbError> {
    let row = bae_store::exactly_one::<SavingShownParams, _>(rows)?;
    let last_save_preset = row.last_used.record()?;
    let presets = row
        .save_presets
        .into_iter()
        .map(bae_preferences::fragments::SavePresetColumns::preset)
        .collect::<Result<Vec<_>, _>>()?;
    #[expect(
        clippy::read_length_branch,
        reason = "applies the preferences deletion rule to the complete preset value in the single saving row"
    )]
    let can_delete_save_preset = SavePreset::can_delete(&presets);
    let filename = bae_preferences::stored_filename_pattern(row.filename_tokens)?;
    let folder = bae_preferences::stored_folder_pattern(row.folder_tokens)?;
    Ok(BridgeSaving {
        save_presets: presets.iter().map(BridgeSavePreset::from_core).collect(),
        can_delete_save_preset,
        filename_pattern: BridgeSaveFilenamePattern::shown(
            filename.pieces(),
            bae_preferences::NamePatternError::from_stored(
                row.filename_pattern_error.as_deref(),
                row.filename_pattern_character.as_deref(),
            )?,
            last_save_preset.codec.clone().into_core().extension(),
        ),
        folder_pattern: BridgeSaveFolderPattern::shown(
            folder.pieces(),
            bae_preferences::NamePatternError::from_stored(
                row.folder_pattern_error.as_deref(),
                row.folder_pattern_character.as_deref(),
            )?,
        ),
        last_save_preset,
    })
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
