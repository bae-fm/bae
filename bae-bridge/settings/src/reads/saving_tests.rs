//! How this device saves, as the settings and the save panel read it.

use super::*;
use crate::types::{
    BridgeNamePatternError, BridgeSaveBitDepth, BridgeSaveFilenamePiece, BridgeSaveFilenameValue,
    BridgeSaveFolderPiece, BridgeSaveFolderValue, BridgeSaveNameNote, BridgeSaveNamePreviewPart,
};
use bae_preferences::{
    NamePattern, NamePiece, PreferencesError, PreferencesRow, SaveCodec, SaveFolderValue,
    SavePreset, SaveSettings,
};
use bae_store::test_fixtures::temp_db;
use bae_util::test_channels::HANG_GUARD;

/// A new library's store.
async fn library() -> (Store, bae_util::test_files::TestFolder) {
    temp_db(bae_app_base::SCHEMA).await
}

/// Edit how this device saves as a setter does.
async fn set_saving(store: &Store, edit: impl FnOnce(&mut SaveSettings) + Send + 'static) {
    PreferencesRow::new(store.clone())
        .edit_save_settings(|saving| {
            edit(saving);
            Ok(())
        })
        .await
        .unwrap();
}

/// The next value `values` delivers, failing the test if none ever comes.
async fn next<T: Clone + PartialEq + Send + 'static>(
    values: &mut coven::LiveQuery<T, DbError>,
) -> T {
    tokio::time::timeout(HANG_GUARD, values.next_inline())
        .await
        .expect("the live query delivers")
        .expect("the store is open")
        .unwrap()
}

#[tokio::test]
async fn a_new_library_saves_at_the_defaults() {
    let (store, _tmp) = library().await;
    let saving = saving(&store).await.unwrap();
    assert_eq!(
        saving.save_presets,
        [
            BridgeSavePreset {
                id: "flac".to_string(),
                name: "FLAC".to_string(),
                codec: BridgeSaveCodec::Flac { bit_depth: BridgeSaveBitDepth::SameAsSource },
            },
            BridgeSavePreset {
                id: "mp3".to_string(),
                name: "MP3".to_string(),
                codec: BridgeSaveCodec::Mp3 { bitrate_kbps: 320 },
            },
        ]
    );
    assert_eq!(
        saving.filename_pattern.pieces,
        [
            BridgeSaveFilenamePiece::Value { value: BridgeSaveFilenameValue::TrackNumber },
            BridgeSaveFilenamePiece::Text { text: " ".to_string() },
            BridgeSaveFilenamePiece::Value { value: BridgeSaveFilenameValue::Title },
        ]
    );
    assert_eq!(
        saving.filename_pattern.note,
        BridgeSaveNameNote::Preview {
            parts: vec![
                BridgeSaveNamePreviewPart::Text { text: "04".into() },
                BridgeSaveNamePreviewPart::Text { text: " ".into() },
                BridgeSaveNamePreviewPart::TrackTitle,
                BridgeSaveNamePreviewPart::Text { text: ".flac".into() },
            ],
        }
    );
    use BridgeSaveFilenameValue::*;
    assert_eq!(
        saving.filename_pattern.add_values,
        Some(vec![Artist, Album, AlbumYear, ReleaseYear, DiscNumber, TrackTotal])
    );
    assert_eq!(
        saving.folder_pattern.note,
        BridgeSaveNameNote::Preview {
            parts: vec![
                BridgeSaveNamePreviewPart::ArtistName,
                BridgeSaveNamePreviewPart::Text { text: " - ".into() },
                BridgeSaveNamePreviewPart::AlbumTitle,
            ],
        }
    );
    use BridgeSaveFolderValue as Folder;
    assert_eq!(
        saving.folder_pattern.add_values,
        Some(vec![Folder::AlbumYear, Folder::ReleaseYear, Folder::Label, Folder::CatalogNumber])
    );
    assert!(saving.can_delete_save_preset);
    assert_eq!(saving.last_save_preset.id, "flac");
}

/// A pattern that can't make a name shows as typed, with why.
#[tokio::test]
async fn a_pattern_that_cant_make_a_name_shows_why() {
    let (store, _tmp) = library().await;
    set_saving(&store, |saving| {
        saving.filename_pattern = NamePattern::new(vec![]);
        saving.folder_pattern = NamePattern::new(vec![
            NamePiece::Value(SaveFolderValue::Label),
            NamePiece::Text(" / ".to_string()),
        ]);
    })
    .await;

    let saving = saving(&store).await.unwrap();
    assert_eq!(saving.filename_pattern.pieces, []);
    assert_eq!(
        saving.filename_pattern.note,
        BridgeSaveNameNote::Invalid { error: BridgeNamePatternError::Empty }
    );
    use BridgeSaveFilenameValue::*;
    assert_eq!(
        saving.filename_pattern.add_values,
        Some(vec![
            TrackNumber,
            Title,
            Artist,
            Album,
            AlbumYear,
            ReleaseYear,
            DiscNumber,
            TrackTotal
        ])
    );
    assert_eq!(
        saving.folder_pattern.pieces,
        [
            BridgeSaveFolderPiece::Value { value: BridgeSaveFolderValue::Label },
            BridgeSaveFolderPiece::Text { text: " / ".to_string() },
        ]
    );
    assert_eq!(
        saving.folder_pattern.note,
        BridgeSaveNameNote::Invalid {
            error: BridgeNamePatternError::ForbiddenCharacter { character: "/".to_string() },
        }
    );
}

/// The saving read follows its own writes, with the last used preset whole.
#[tokio::test]
async fn the_saving_follows_the_save_settings() {
    let (store, _tmp) = library().await;
    let mut values = subscribe_saving(&store);
    let initial = next(&mut values).await;
    assert_eq!(initial.last_save_preset.id, "flac");
    assert!(initial.can_delete_save_preset);

    set_saving(&store, |saving| {
        saving.delete_save_preset("flac").unwrap();
        use SaveFolderValue::*;
        saving.folder_pattern = NamePattern::new(
            [Artist, Album, AlbumYear, ReleaseYear, Label, CatalogNumber]
                .map(NamePiece::Value)
                .to_vec(),
        );
    })
    .await;
    let changed = next(&mut values).await;
    assert_eq!(changed.last_save_preset.name, "MP3");
    assert_eq!(changed.last_save_preset.codec, BridgeSaveCodec::Mp3 { bitrate_kbps: 320 });
    assert!(!changed.can_delete_save_preset);
    assert_eq!(changed.folder_pattern.add_values, None);
    let BridgeSaveNameNote::Preview { parts } = &changed.filename_pattern.note else {
        panic!("the default file name pattern has a preview");
    };
    assert_eq!(parts.last(), Some(&BridgeSaveNamePreviewPart::Text { text: ".mp3".into() }));
    use BridgeSaveNamePreviewPart::*;
    assert_eq!(
        changed.folder_pattern.note,
        BridgeSaveNameNote::Preview {
            parts: vec![
                ArtistName,
                AlbumTitle,
                Text { text: "1992".into() },
                Text { text: "2020".into() },
                LabelName,
                Text { text: "HR-1042".into() },
            ],
        }
    );
    let refused = PreferencesRow::new(store.clone())
        .delete_save_preset(changed.last_save_preset.id.clone())
        .await;
    assert!(matches!(refused, Err(PreferencesError::Invalid(_))), "{refused:?}");
    assert_eq!(saving(&store).await.unwrap(), changed);
}

/// The format editor reads its preset by id, sees each edit to it, and gets no
/// preset once the person deletes it.
#[tokio::test]
async fn a_preset_is_read_by_its_id_until_it_is_deleted() {
    let (store, _tmp) = library().await;
    let mut mp3 = subscribe_save_preset(&store, "mp3".to_string());
    assert_eq!(next(&mut mp3).await.map(|preset| preset.name), Some("MP3".to_string()));

    set_saving(&store, |saving| saving.presets[1].name = "MP3 V0".to_string()).await;
    assert_eq!(next(&mut mp3).await.map(|preset| preset.name), Some("MP3 V0".to_string()));

    set_saving(&store, |saving| saving.presets.truncate(1)).await;
    assert_eq!(next(&mut mp3).await, None);
}

/// A save panel reads its menu and its choice through one query whose
/// selection moves in place: the formats in menu order, with the selected one
/// chosen while a row holds it, else the last used one, and the selected one
/// once its row arrives.
#[tokio::test]
async fn the_save_choice_marks_the_selected_format_or_the_last_used() {
    let (store, _tmp) = library().await;
    let mut choice = subscribe_save_choice(&store, "flac".to_string());
    let requests = choice.requests();
    let mut next_choice = async || {
        let rows = tokio::time::timeout(HANG_GUARD, choice.next_inline())
            .await
            .expect("the live query delivers")
            .expect("the store is open")
            .result
            .unwrap();
        let ids: Vec<String> = rows.iter().map(|row| row.preset.id.clone()).collect();
        let chosen: Vec<String> =
            rows.iter().filter(|row| row.chosen).map(|row| row.preset.id.clone()).collect();
        (ids, chosen)
    };
    let (ids, chosen) = next_choice().await;
    assert_eq!(ids, ["flac", "mp3"]);
    assert_eq!(chosen, ["flac"]);

    requests.set("mp3".to_string()).unwrap();
    assert_eq!(next_choice().await.1, ["mp3"]);

    requests.set("car".to_string()).unwrap();
    assert_eq!(next_choice().await.1, ["flac"], "no row holds the selection: the last used");

    set_saving(&store, |saving| {
        saving
            .add_save_preset(SavePreset {
                id: "car".to_string(),
                name: "Car".to_string(),
                codec: SaveCodec::Mp3 { bitrate_kbps: 192 },
            })
            .unwrap()
    })
    .await;
    let (ids, chosen) = next_choice().await;
    assert_eq!(ids, ["flac", "mp3", "car"]);
    assert_eq!(chosen, ["car"], "the selection is chosen once its row exists");

    set_saving(&store, |saving| saving.delete_save_preset("car").unwrap()).await;
    assert_eq!(next_choice().await.1, ["flac"], "a deleted selection shows the last used");
}
