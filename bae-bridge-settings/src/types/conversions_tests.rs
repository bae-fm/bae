//! Save presets and name pieces cross to core and back.

use super::*;

#[test]
fn export_preset_round_trips() {
    let core = bae_preferences::SavePreset {
        id: "preset-1".to_string(),
        name: "Preset One".to_string(),
        codec: bae_preferences::SaveCodec::Flac {
            bit_depth: bae_preferences::SaveBitDepth::SameAsSource,
        },
    };
    let bridge = BridgeSavePreset::from_core(&core);
    assert_eq!(core, bridge.into_core());
}

#[test]
fn a_piece_round_trips_through_the_bridge() {
    let piece = bae_preferences::NamePiece::Text("  - ".to_string());
    assert_eq!(BridgeSaveFilenamePiece::from_core(&piece).into_core(), piece);
    let piece = bae_preferences::NamePiece::Value(bae_preferences::SaveFolderValue::ReleaseYear);
    assert_eq!(BridgeSaveFolderPiece::from_core(&piece).into_core(), piece);
}
