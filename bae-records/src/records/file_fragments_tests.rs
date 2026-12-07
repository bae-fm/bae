use super::ShownImageTypesParams;
use bae_util::content_type::ContentType;
use std::collections::BTreeSet;

/// The images bae can show are the formats a cover can be made from.
#[tokio::test]
async fn the_showable_image_types_are_the_cover_formats() {
    let (db, _tmp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let rows = db.read_rows(ShownImageTypesParams {}).await.unwrap();
    let shown: BTreeSet<String> = rows.into_iter().map(|row| row.shown.content_type).collect();
    let covers: BTreeSet<String> = ContentType::SUPPORTED_COVERS
        .iter()
        .map(|content_type| content_type.as_str().to_string())
        .collect();
    assert_eq!(shown, covers);
}

/// A release file states whether it is an image bae can show and whether a
/// track plays from it: an audio file a track reads does, and an image or an
/// audio file no track reads doesn't.
#[tokio::test]
async fn a_release_file_states_whether_it_shows_and_whether_a_track_plays_it() {
    use crate::test_fixtures::{person_album_release, test_records, RELEASE_A, TRACK_A};
    let (db, folder) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = test_records(&db);
    person_album_release().tracks(RELEASE_A, &[(TRACK_A, "Track Title A")]).write(&records).await;
    crate::test_fixtures::audio::store_audio(&records, &folder, RELEASE_A, TRACK_A, false).await;
    for (id, name, content_type, role) in [
        (
            "7e2b1c40-5a6d-4f83-b9e0-1c2d3e4f5a61",
            "scans/front.jpg",
            ContentType::Jpeg,
            crate::ReleaseFileRole::Artwork,
        ),
        (
            "7e2b1c40-5a6d-4f83-b9e0-1c2d3e4f5a62",
            "unread.flac",
            ContentType::Flac,
            crate::ReleaseFileRole::Other,
        ),
    ] {
        let original = folder.write(id, vec![0u8; 10]);
        let file = crate::NewReleaseFile::new(
            RELEASE_A,
            name,
            content_type,
            role,
            id.to_string(),
            time::UtcDateTime::now(),
        );
        records.insert_file_for_test(&file, &original).await.unwrap();
    }

    let rows = db.read_rows(super::FilesOfReleaseParams { release: RELEASE_A.to_string() }).await;

    let read: Vec<_> = rows
        .unwrap()
        .into_iter()
        .map(|row| {
            let file = row.listed;
            (file.record.listed.original_filename, file.showable_image, file.plays_tracks)
        })
        .collect();
    assert_eq!(
        read,
        [
            (format!("{TRACK_A}-0.flac"), false, true),
            ("scans/front.jpg".to_string(), true, false),
            ("unread.flac".to_string(), false, false),
        ]
    );
}
