use super::OneReleaseWithGalleryParams;
use crate::test_fixtures::audio::store_audio;
use crate::test_fixtures::{
    person_album_release, test_cover, test_records, ALBUM_A, PERSON_PRIMARY, RELEASE_A, TRACK_A,
    TRACK_B,
};
use bae_util::content_type::ContentType;

const COVER_FILE: &str = "3c1f6a20-7d4e-4b8a-9e15-2a6b0c9d8e71";
const IMAGE_TWO: &str = "3c1f6a20-7d4e-4b8a-9e15-2a6b0c9d8e72";
const IMAGE_TEN: &str = "3c1f6a20-7d4e-4b8a-9e15-2a6b0c9d8e73";
const DOCUMENT: &str = "3c1f6a20-7d4e-4b8a-9e15-2a6b0c9d8e74";

/// One gallery entry as the gallery's JSON array states it.
#[derive(Debug, PartialEq, serde::Deserialize)]
struct Entry {
    id: String,
    cover: bool,
    file_id: Option<String>,
    name: Option<String>,
}

/// `RELEASE_A` of the 2026 album `ALBUM_A`, credited to `PERSON_PRIMARY`,
/// with `TRACK_A` (1 s) then `TRACK_B` (2.5 s), each a whole FLAC file, and
/// four more files: three images bae can show and a PDF.
async fn release() -> (bae_store::Store, bae_util::test_files::TestFolder, crate::Records) {
    let (db, folder) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = test_records(&db);
    person_album_release()
        .tracks(RELEASE_A, &[(TRACK_A, "Track Title A"), (TRACK_B, "Track Title B")])
        .edit(|rows| {
            rows.tracks[0].duration_ms = 1_000;
            rows.tracks[1].duration_ms = 2_500;
        })
        .write(&records)
        .await;
    store_audio(&records, &folder, RELEASE_A, TRACK_A, false).await;
    store_audio(&records, &folder, RELEASE_A, TRACK_B, false).await;
    for (id, name, content_type, role) in [
        (COVER_FILE, "scans/front.jpg", ContentType::Jpeg, crate::ReleaseFileRole::Artwork),
        (IMAGE_TEN, "scans/page 10.png", ContentType::Png, crate::ReleaseFileRole::Artwork),
        (IMAGE_TWO, "scans/page 2.png", ContentType::Png, crate::ReleaseFileRole::Artwork),
        (DOCUMENT, "notes.pdf", ContentType::Pdf, crate::ReleaseFileRole::Other),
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
    (db, folder, records)
}

async fn read(db: &bae_store::Store) -> super::OneReleaseWithGalleryRow {
    db.read_row(OneReleaseWithGalleryParams { release: RELEASE_A.to_string() }).await.unwrap()
}

fn gallery(row: &super::OneReleaseWithGalleryRow) -> Vec<Entry> {
    serde_json::from_str(&row.shown.gallery).unwrap()
}

fn image(id: &str, name: &str, cover: bool) -> Entry {
    Entry { id: id.to_string(), cover, file_id: Some(id.to_string()), name: Some(name.to_string()) }
}

/// A release states its album, the year it shows (its album's while it
/// states none), its number in its album, how many tracks it has and how long
/// they play, and no cover version while it has no cover.
#[tokio::test]
async fn a_release_states_its_album_and_its_tracks_together() {
    let (db, _folder, _records) = release().await;

    let held = read(&db).await.held;

    assert_eq!(held.release_id, RELEASE_A);
    assert_eq!(held.album_id, ALBUM_A);
    assert_eq!(held.album_title, "Album Title A");
    assert_eq!((held.year, held.album_year, held.shown_year), (None, Some(2026), Some(2026)));
    assert_eq!(held.release_number, Some(1));
    assert_eq!(held.track_count, 2);
    let credits: Vec<serde_json::Value> =
        serde_json::from_str(&held.album_credits.unwrap().credits).unwrap();
    assert_eq!(credits[0]["id"], PERSON_PRIMARY);
    assert_eq!(held.total_duration.total_duration_ms, 3_500);
    assert!(!held.is_compilation);
    assert_eq!(held.cover_version, None);
}

/// The year a release states wins over its album's.
#[tokio::test]
async fn a_release_shows_its_own_year_over_its_albums() {
    let (db, _folder) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    person_album_release()
        .edit(|rows| rows.releases[0].pressing.typed.year = Some(1999))
        .write(&test_records(&db))
        .await;

    let held = read(&db).await.held;

    assert_eq!((held.year, held.album_year, held.shown_year), (Some(1999), Some(2026), Some(1999)));
}

/// A cover made from one of the release's images is that image's entry, first
/// in the gallery, and the other images follow in the release's file order;
/// files that are no image bae can show stay out.
#[tokio::test]
async fn a_cover_made_from_an_image_is_that_images_entry() {
    let (db, _folder, records) = release().await;
    records
        .write_cover(crate::NewCover {
            picture: crate::NewCoverPicture::ReleaseFile { file_id: COVER_FILE.to_string() },
            ..test_cover(RELEASE_A, b"cover")
        })
        .await
        .unwrap();

    let row = read(&db).await;

    assert!(row.held.cover_version.is_some());
    assert_eq!(
        gallery(&row),
        [
            image(COVER_FILE, "scans/front.jpg", true),
            image(IMAGE_TWO, "scans/page 2.png", false),
            image(IMAGE_TEN, "scans/page 10.png", false),
        ]
    );
}

/// A cover that keeps a catalog image is an entry of its own, before the
/// release's images.
#[tokio::test]
async fn a_cover_of_its_own_comes_first_with_no_file() {
    let (db, _folder, records) = release().await;
    records.write_cover(test_cover(RELEASE_A, b"cover")).await.unwrap();

    let row = read(&db).await;

    let own = Entry { id: "cover".to_string(), cover: true, file_id: None, name: None };
    assert_eq!(
        gallery(&row),
        [
            own,
            image(COVER_FILE, "scans/front.jpg", false),
            image(IMAGE_TWO, "scans/page 2.png", false),
            image(IMAGE_TEN, "scans/page 10.png", false),
        ]
    );
}

/// A release with no cover and no image has an empty gallery.
#[tokio::test]
async fn a_release_with_no_pictures_has_an_empty_gallery() {
    let (db, _folder) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    person_album_release().write(&test_records(&db)).await;

    assert_eq!(gallery(&read(&db).await), []);
}
