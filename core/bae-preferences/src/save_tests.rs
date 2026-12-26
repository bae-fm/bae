use super::*;

#[test]
fn a_file_pattern_using_each_value_has_a_preview_and_no_add_choices() {
    use SaveFilenameValue::*;
    use SaveNamePreviewPart::*;

    let pattern = NamePattern::new(vec![
        NamePiece::Value(DiscNumber),
        NamePiece::Text(" - ".into()),
        NamePiece::Value(TrackNumber),
        NamePiece::Value(TrackTotal),
        NamePiece::Value(Title),
        NamePiece::Value(Artist),
        NamePiece::Value(Album),
        NamePiece::Value(AlbumYear),
        NamePiece::Value(ReleaseYear),
    ]);
    let details = pattern.into_details(None, &SaveCodec::Aac { bitrate_kbps: 192 });
    assert_eq!(details.add_values, None);
    assert_eq!(
        details.preview.unwrap(),
        [
            Text("1".into()),
            Text(" - ".into()),
            Text("04".into()),
            Text("12".into()),
            TrackTitle,
            ArtistName,
            AlbumTitle,
            Text("1992".into()),
            Text("2020".into()),
            Text(".m4a".into()),
        ]
    );
}

#[test]
fn a_lossy_format_saves_only_at_the_bitrates_its_encoder_writes() {
    let preset = |codec: SaveCodec| SavePreset {
        id: "preset".to_string(),
        name: "Preset".to_string(),
        codec,
    };

    preset(SaveCodec::Aac { bitrate_kbps: 96 }).validate().unwrap();
    preset(SaveCodec::Aac { bitrate_kbps: 320 }).validate().unwrap();
    // Between two listed rates the encoder rounds; the format refuses instead.
    let err = preset(SaveCodec::Aac { bitrate_kbps: 100 })
        .validate()
        .expect_err("a bitrate between two listed rates must be rejected");
    assert!(err.to_string().contains("unsupported AAC bitrate"));
    let err = preset(SaveCodec::Aac { bitrate_kbps: 64 }).validate().expect_err("AAC starts at 96");
    assert!(err.to_string().contains("unsupported AAC bitrate"));
    preset(SaveCodec::OpusOgg { bitrate_kbps: 64 }).validate().unwrap();
    preset(SaveCodec::OpusOgg { bitrate_kbps: 256 }).validate().unwrap();
    preset(SaveCodec::OpusOgg { bitrate_kbps: 320 }).validate().expect_err("Opus ends at 256");
    preset(SaveCodec::Mp3 { bitrate_kbps: 40 }).validate().unwrap();
    preset(SaveCodec::Mp3 { bitrate_kbps: 100 }).validate().expect_err("MP3 has no 100");
}

#[test]
fn each_lossy_format_lists_the_bitrates_its_encoder_writes() {
    assert_eq!(
        SaveFormat::Mp3.bitrates_kbps(),
        Some(&[32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320][..])
    );
    assert_eq!(SaveFormat::Aac.bitrates_kbps(), Some(&[96, 128, 160, 192, 256, 320][..]));
    assert_eq!(SaveFormat::OpusOgg.bitrates_kbps(), Some(&[64, 96, 128, 160, 192, 256][..]));
    for lossless in [SaveFormat::Flac, SaveFormat::Wav, SaveFormat::Aiff] {
        assert_eq!(lossless.bitrates_kbps(), None);
    }
}

#[test]
fn formats_are_offered_lossless_first_then_lossy() {
    assert_eq!(
        SaveFormat::ALL,
        [
            SaveFormat::Flac,
            SaveFormat::Wav,
            SaveFormat::Aiff,
            SaveFormat::Mp3,
            SaveFormat::Aac,
            SaveFormat::OpusOgg,
        ]
    );
    assert_eq!(
        SaveFormat::groups(),
        vec![
            vec![SaveFormat::Flac, SaveFormat::Wav, SaveFormat::Aiff],
            vec![SaveFormat::Mp3, SaveFormat::Aac, SaveFormat::OpusOgg],
        ]
    );
}

/// A lossless format starts at the source's depth; 16 bits is the other
/// choice. A source with no depth of its own (lossy audio) writes 16 bits,
/// the depth a decoder hands out for it.
#[test]
fn a_bit_depth_resolves_against_the_source_track() {
    use std::num::NonZeroU32;
    let depth = |bits| NonZeroU32::new(bits);
    assert_eq!(SaveBitDepth::SameAsSource.bits(depth(24)), 24);
    assert_eq!(SaveBitDepth::SameAsSource.bits(depth(16)), 16);
    assert_eq!(SaveBitDepth::SameAsSource.bits(depth(32)), 32);
    assert_eq!(SaveBitDepth::SameAsSource.bits(None), 16);
    assert_eq!(SaveBitDepth::Bits16.bits(depth(24)), 16);
    assert_eq!(SaveBitDepth::Bits16.bits(None), 16);
}

/// Switching a format carries the setting that still applies: the bit depth
/// across lossless formats, the bitrate across lossy ones (to the nearest the
/// new format writes); crossing between the two starts the new format's codec.
#[test]
fn switching_format_carries_the_setting_that_still_applies() {
    assert_eq!(
        SaveCodec::Flac { bit_depth: SaveBitDepth::Bits16 }.switched_to(SaveFormat::Aiff),
        SaveCodec::Aiff { bit_depth: SaveBitDepth::Bits16 }
    );
    assert_eq!(
        SaveCodec::Aac { bitrate_kbps: 320 }.switched_to(SaveFormat::Mp3),
        SaveCodec::Mp3 { bitrate_kbps: 320 }
    );
    assert_eq!(
        SaveCodec::Mp3 { bitrate_kbps: 40 }.switched_to(SaveFormat::Aac),
        SaveCodec::Aac { bitrate_kbps: 96 }
    );
    assert_eq!(
        SaveCodec::Mp3 { bitrate_kbps: 320 }.switched_to(SaveFormat::OpusOgg),
        SaveCodec::OpusOgg { bitrate_kbps: 256 }
    );
    assert_eq!(
        SaveCodec::Flac { bit_depth: SaveBitDepth::Bits16 }.switched_to(SaveFormat::Aac),
        SaveCodec::Aac { bitrate_kbps: 256 }
    );
    assert_eq!(
        SaveCodec::OpusOgg { bitrate_kbps: 96 }.switched_to(SaveFormat::Wav),
        SaveCodec::Wav { bit_depth: SaveBitDepth::SameAsSource }
    );
}

/// A preset switched to any format starts at a codec of that format that
/// saves, and a lossy format accepts exactly the bitrates it offers.
#[test]
fn each_format_starts_at_a_codec_of_its_own_that_saves() {
    for format in SaveFormat::ALL {
        let codec = format.default_codec();
        assert_eq!(codec.format(), format);
        let preset = |codec: SaveCodec| SavePreset {
            id: "preset".to_string(),
            name: "Preset".to_string(),
            codec,
        };
        preset(codec.clone()).validate().unwrap();
        if let Some(accepted) = format.bitrates_kbps() {
            let at = |bitrate_kbps| match codec {
                SaveCodec::Mp3 { .. } => SaveCodec::Mp3 { bitrate_kbps },
                SaveCodec::Aac { .. } => SaveCodec::Aac { bitrate_kbps },
                SaveCodec::OpusOgg { .. } => SaveCodec::OpusOgg { bitrate_kbps },
                SaveCodec::Flac { .. } | SaveCodec::Wav { .. } | SaveCodec::Aiff { .. } => {
                    panic!("{format:?} is lossless and has no bitrates")
                }
            };
            for bitrate_kbps in accepted {
                preset(at(*bitrate_kbps)).validate().unwrap();
            }
            preset(at(accepted[0] - 1)).validate().expect_err("below the list");
            preset(at(accepted[accepted.len() - 1] + 1)).validate().expect_err("above the list");
        }
    }
}

/// Add format's preset: FLAC at its starting depth, named for the format,
#[test]
fn a_new_preset_is_a_valid_flac_preset_with_its_own_id() {
    let ids = coven::SequentialIds::new();
    let preset = SavePreset::new_flac(&ids, &[], Numerals::LATIN);
    let other = SavePreset::new_flac(&ids, &[], Numerals::LATIN);

    preset.validate().unwrap();
    assert_ne!(preset.id, other.id, "each new preset has an id of its own");
    assert_eq!(
        SavePreset { id: "new".to_string(), ..preset },
        SavePreset {
            id: "new".to_string(),
            name: "FLAC".to_string(),
            codec: SaveCodec::Flac { bit_depth: SaveBitDepth::SameAsSource },
        }
    );
}

/// A new format takes its format's name, then the format's name and the next
/// free number from 2: a name taken by another format, whatever its codec, is
/// skipped.
#[test]
fn a_new_format_is_named_with_the_next_free_number() {
    let ids = coven::SequentialIds::new();
    let named = |name: &str| SavePreset {
        name: name.to_string(),
        ..SavePreset::new_flac(&ids, &[], Numerals::LATIN)
    };

    assert_eq!(SavePreset::new_flac(&ids, &[], Numerals::LATIN).name, "FLAC");
    assert_eq!(SavePreset::new_flac(&ids, &[named("FLAC")], Numerals::LATIN).name, "FLAC (2)");
    assert_eq!(
        SavePreset::new_flac(&ids, &[named("FLAC"), named("FLAC (2)")], Numerals::LATIN).name,
        "FLAC (3)"
    );
    assert_eq!(
        SavePreset::new_flac(&ids, &[named("FLAC"), named("FLAC (3)")], Numerals::LATIN).name,
        "FLAC (2)",
        "the first free number, not the one after the last"
    );
    assert_eq!(SavePreset::new_flac(&ids, &[named("Phone")], Numerals::LATIN).name, "FLAC");
}

/// Changing a format re-prefills its name while the name is still a prefill of
/// the format it had, and leaves a name the person wrote alone.
#[test]
fn a_prefilled_name_follows_a_format_change() {
    let change = |name: &str, from, to, taken: &[&str]| {
        SaveFormat::name_after_change(name, from, to, taken, Numerals::LATIN)
    };
    assert_eq!(change("FLAC", SaveFormat::Flac, SaveFormat::Mp3, &[]), "MP3");
    assert_eq!(change("FLAC (2)", SaveFormat::Flac, SaveFormat::Mp3, &["MP3"]), "MP3 (2)");
    assert_eq!(change("MP3 (2)", SaveFormat::Mp3, SaveFormat::Flac, &["FLAC"]), "FLAC (2)");
    assert_eq!(change("Phone", SaveFormat::Flac, SaveFormat::Mp3, &["MP3"]), "Phone");
    assert_eq!(change("FLAC (1)", SaveFormat::Flac, SaveFormat::Mp3, &[]), "FLAC (1)");
    assert_eq!(change("FLAC of mine", SaveFormat::Flac, SaveFormat::Mp3, &[]), "FLAC of mine");
}

/// A name is taken when another format has it; a format's own name is not.
#[test]
fn a_name_is_taken_only_by_another_format() {
    let ids = coven::SequentialIds::new();
    let flac = SavePreset::new_flac(&ids, &[], Numerals::LATIN);
    let mp3 =
        SavePreset { name: "MP3".to_string(), ..SavePreset::new_flac(&ids, &[], Numerals::LATIN) };
    let presets = vec![flac.clone(), mp3.clone()];

    assert!(SavePreset::name_taken("MP3", &flac.id, &presets));
    assert!(!SavePreset::name_taken("MP3", &mp3.id, &presets));
    assert!(!SavePreset::name_taken("Phone", &flac.id, &presets));
}

/// The number in a name is written in the digits of the viewer's language, and
/// only those digits make a name a prefill.
#[test]
fn a_numbered_name_uses_the_digits_it_is_given() {
    let ids = coven::SequentialIds::new();
    let arabic = Numerals::from_zero_digit("٠").unwrap();
    let named = |name: &str| SavePreset {
        name: name.to_string(),
        ..SavePreset::new_flac(&ids, &[], arabic)
    };

    assert_eq!(SavePreset::new_flac(&ids, &[named("FLAC")], arabic).name, "FLAC (٢)");
    assert_eq!(
        SavePreset::new_flac(&ids, &[named("FLAC"), named("FLAC (٢)")], arabic).name,
        "FLAC (٣)"
    );
    let change = |name: &str| {
        SaveFormat::name_after_change(name, SaveFormat::Flac, SaveFormat::Mp3, &["MP3"], arabic)
    };
    assert_eq!(change("FLAC (٢)"), "MP3 (٢)");
    assert_eq!(change("FLAC (2)"), "FLAC (2)", "Latin digits are not this language's prefill");
    assert_eq!(Numerals::LATIN.write(12), "12");
    assert_eq!(arabic.write(10), "١٠");
    assert_eq!(arabic.read("١٠"), Some(10));
    assert_eq!(arabic.read("1٠"), None);
    assert_eq!(arabic.read(""), None);
}

/// A zero digit that does not start a run of ten decimal digits is refused, so
/// no `Numerals` holds one.
#[test]
fn a_zero_digit_must_start_ten_decimal_digits() {
    for valid in ["0", "٠", "۰", "०", "০", "๐", "０"] {
        Numerals::from_zero_digit(valid).unwrap_or_else(|error| panic!("{valid}: {error}"));
    }
    for invalid in ["", "00", "a", "1", "9", "٩", " ", "²", "\u{10FFFF}"] {
        assert!(Numerals::from_zero_digit(invalid).is_err(), "{invalid:?}");
    }
}

/// The save settings a new library starts with, with the default FLAC and MP3
/// formats.
fn default_settings() -> crate::SaveSettings {
    crate::SaveSettings::default()
}

/// Deleting the format last used makes the first format left the last used,
/// so the next save starts there.
#[test]
fn deleting_the_last_used_format_makes_the_first_remaining_the_last_used() {
    let mut saving = default_settings();
    saving.last_save_preset = saving.presets[1].clone();

    saving.delete_save_preset("mp3").unwrap();

    assert!(saving.presets.iter().all(|preset| preset.id != "mp3"));
    assert_eq!(saving.last_save_preset.id, "flac");
}

/// Deleting a format that is not the last used leaves the last used alone.
#[test]
fn deleting_another_format_keeps_the_last_used() {
    let mut saving = default_settings();
    saving.last_save_preset = saving.presets[0].clone();

    saving.delete_save_preset("mp3").unwrap();

    assert_eq!(saving.last_save_preset.id, "flac");
}

/// The save settings refuse to delete the only format left.
#[test]
fn the_only_format_left_is_never_deleted() {
    let mut saving = default_settings();
    saving.delete_save_preset("mp3").unwrap();

    let err = saving.delete_save_preset("flac").expect_err("the settings keep the only format");

    assert!(err.to_string().contains("at least one"), "{err}");
    assert_eq!(saving.presets.len(), 1);
}

/// The save settings refuse to rename a format to a name another format has,
/// and a format keeps its own name.
#[test]
fn changing_a_format_refuses_a_name_another_format_has() {
    let mut saving = default_settings();

    let renamed = saving.rename_save_preset("mp3", "FLAC".to_string());
    assert!(
        matches!(&renamed, Err(PreferencesError::NameTaken(name)) if name == "FLAC"),
        "{renamed:?}"
    );
    let names: Vec<_> = saving.presets.iter().map(|preset| preset.name.as_str()).collect();
    assert_eq!(names, ["FLAC", "MP3"], "the refused write changes no format");

    let mp3 = saving.presets[1].clone();
    saving.rename_save_preset("mp3", "MP3".to_string()).unwrap();
    assert_eq!(saving.presets[1], mp3, "a format keeps its own name");
}

#[test]
fn a_rename_keeps_the_codec() {
    let mut saving = default_settings();
    saving.last_save_preset = saving.presets[1].clone();
    saving.change_save_preset_quality("mp3", SaveQuality::BitrateKbps(192)).unwrap();

    saving.rename_save_preset("mp3", "Car".to_string()).unwrap();

    assert_eq!(saving.presets[1].name, "Car");
    assert_eq!(saving.presets[1].codec, SaveCodec::Mp3 { bitrate_kbps: 192 });
    assert_eq!(saving.last_save_preset, saving.presets[1]);

    let blank = saving.rename_save_preset("mp3", " ".to_string());
    assert!(matches!(blank, Err(PreferencesError::Invalid(_))), "{blank:?}");
    assert_eq!(saving.presets[1].name, "Car");
}

#[test]
fn a_change_of_quality_keeps_the_name_and_format() {
    let mut saving = default_settings();
    saving.rename_save_preset("flac", "Car".to_string()).unwrap();
    saving.last_save_preset = saving.presets[0].clone();

    let bits_16 = SaveQuality::BitDepth(SaveBitDepth::Bits16);
    saving.change_save_preset_quality("flac", bits_16).unwrap();

    assert_eq!(saving.presets[0].name, "Car");
    assert_eq!(saving.presets[0].codec, SaveCodec::Flac { bit_depth: SaveBitDepth::Bits16 });
    assert_eq!(saving.last_save_preset, saving.presets[0]);
}

/// Checks that core refuses `quality` for the format `id`, and changes no format.
fn refuses_quality(id: &str, quality: SaveQuality) {
    let mut saving = default_settings();
    let before = saving.presets.clone();

    let written = saving.change_save_preset_quality(id, quality);

    assert!(matches!(written, Err(PreferencesError::Invalid(_))), "{written:?}");
    assert_eq!(saving.presets, before);
}

#[test]
fn a_bit_depth_for_a_lossy_codec_is_refused() {
    refuses_quality("mp3", SaveQuality::BitDepth(SaveBitDepth::Bits16));
}

#[test]
fn a_bitrate_for_a_lossless_codec_is_refused() {
    refuses_quality("flac", SaveQuality::BitrateKbps(192));
}

#[test]
fn a_bitrate_the_codec_does_not_list_is_refused() {
    refuses_quality("mp3", SaveQuality::BitrateKbps(100));
}

/// A new format takes its name from the formats stored before it, so two adds in a row never ask
/// for one name.
#[test]
fn each_new_format_is_named_beside_the_stored_ones() {
    let ids = coven::SequentialIds::new();
    let mut saving = default_settings();

    let first = saving.add_new_save_preset(&ids, Numerals::LATIN);
    let second = saving.add_new_save_preset(&ids, Numerals::LATIN);

    assert_ne!(first, second);
    let added: Vec<_> = saving.presets.iter().skip(2).map(|preset| preset.name.as_str()).collect();
    assert_eq!(added, ["FLAC (2)", "FLAC (3)"]);
}

/// A format switched to another codec takes that codec's name, free among the
/// other formats' names as stored, while its name is still as it was made, and
/// keeps a name the person wrote.
#[test]
fn changing_a_format_renames_it_from_the_stored_formats() {
    let mut saving = default_settings();

    saving.change_save_preset_format("flac", SaveFormat::Mp3, Numerals::LATIN).unwrap();
    assert_eq!(saving.presets[0].name, "MP3 (2)");
    assert_eq!(saving.presets[0].codec, SaveFormat::Mp3.default_codec());

    saving.rename_save_preset("mp3", "Car".to_string()).unwrap();
    saving.change_save_preset_format("mp3", SaveFormat::Aac, Numerals::LATIN).unwrap();
    assert_eq!(saving.presets[1].name, "Car");
    assert_eq!(saving.presets[1].codec, SaveCodec::Aac { bitrate_kbps: 320 });

    let missing = saving.change_save_preset_format("none", SaveFormat::Flac, Numerals::LATIN);
    assert!(matches!(missing, Err(PreferencesError::Invalid(_))), "{missing:?}");
}
