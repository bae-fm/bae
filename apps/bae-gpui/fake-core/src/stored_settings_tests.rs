use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::{LibrarySessionHandle, LibrarySettings};

use crate::fake_core_contract::{answer, change, host, open};

#[test]
fn add_new_save_preset() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let mut preset = crate::fake_seed().saving.last_save_preset;
    preset.id = "another".into();
    preset.name = "Another preset".into();
    settings.stored.new_presets.lock().unwrap().set("0".into(), vec![Ok(preset.clone())]);
    change(
        handle.answers(),
        "add_new_save_preset",
        settings.subscribe_saving(),
        || settings.stored.add_new_save_preset("0".into()),
        |saving, id| {
            assert_eq!(id, "another");
            assert_eq!(saving.save_presets.last(), Some(&preset));
        },
    );
}

#[test]
fn rename_save_preset() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let mut preset = crate::fake_seed().saving.last_save_preset;
    preset.name = "Changed preset".into();
    change(
        handle.answers(),
        "rename_save_preset",
        settings.stored.subscribe_save_preset(preset.id.clone()),
        || settings.stored.rename_save_preset(preset.id.clone(), preset.name.clone()),
        |read, reply| {
            assert_eq!(read, Some(preset.clone()));
            assert_eq!(reply, BridgeSavePresetWrite::Saved);
        },
    );
}

#[test]
fn change_save_preset_quality() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let mut preset = crate::fake_seed().saving.last_save_preset;
    let bit_depth = BridgeSaveBitDepth::Bits16;
    preset.codec = BridgeSaveCodec::Flac { bit_depth };
    change(
        handle.answers(),
        "change_save_preset_quality",
        settings.stored.subscribe_save_preset(preset.id.clone()),
        || {
            let quality = BridgeSaveQuality::BitDepth { bit_depth };
            settings.stored.change_save_preset_quality(preset.id.clone(), quality)
        },
        |read, ()| assert_eq!(read, Some(preset.clone())),
    );
}

#[test]
fn change_save_preset_format() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let mut preset = crate::fake_seed().saving.last_save_preset;
    preset.codec = bridge_save_format_default_codec(BridgeSaveFormat::Wav);
    settings
        .stored
        .formats
        .lock()
        .unwrap()
        .set((preset.id.clone(), BridgeSaveFormat::Wav), vec![Ok(preset.clone())]);
    change(
        handle.answers(),
        "change_save_preset_format",
        settings.stored.subscribe_save_preset(preset.id.clone()),
        || {
            settings.stored.change_save_preset_format(
                preset.id.clone(),
                BridgeSaveFormat::Wav,
                "0".into(),
            )
        },
        |read, ()| assert_eq!(read, Some(preset.clone())),
    );
}

#[test]
fn delete_save_preset() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let mut preset = crate::fake_seed().saving.last_save_preset;
    preset.id = "another".into();
    preset.name = "Another preset".into();
    settings.stored.new_presets.lock().unwrap().set("0".into(), vec![Ok(preset.clone())]);
    answer(handle.answers(), settings.stored.add_new_save_preset("0".into())).unwrap();
    let choice = settings.stored.subscribe_save_choice(preset.id.clone());
    change(
        handle.answers(),
        "delete_save_preset",
        choice.values,
        || settings.stored.delete_save_preset(preset.id.clone()),
        |choices, ()| {
            assert!(matches!(choices.as_slice(), [row] if row.chosen && row.preset.id == "flac"))
        },
    );
}

#[test]
fn set_filename_pieces() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let mut pattern = crate::fake_seed().saving.filename_pattern;
    pattern.add_values = None;
    settings
        .stored
        .filenames
        .lock()
        .unwrap()
        .set(pattern.pieces.clone(), vec![Ok(pattern.clone())]);
    change(
        handle.answers(),
        "set_filename_pieces",
        settings.subscribe_saving(),
        || settings.stored.set_filename_pieces(pattern.pieces.clone()),
        |saving, ()| assert_eq!(saving.filename_pattern, pattern),
    );
}

#[test]
fn set_folder_pieces() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let mut pattern = crate::fake_seed().saving.folder_pattern;
    pattern.add_values = None;
    settings.stored.folders.lock().unwrap().set(pattern.pieces.clone(), vec![Ok(pattern.clone())]);
    change(
        handle.answers(),
        "set_folder_pieces",
        settings.subscribe_saving(),
        || settings.stored.set_folder_pieces(pattern.pieces.clone()),
        |saving, ()| assert_eq!(saving.folder_pattern, pattern),
    );
}
