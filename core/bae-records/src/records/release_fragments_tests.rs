use super::ReleaseAsStatedParams;
use crate::test_fixtures::audio::store_audio;
use crate::test_fixtures::{
    person_album_release, test_cover, test_records, ALBUM_A, PERSON_PRIMARY, RELEASE_A, TRACK_A,
    TRACK_B,
};

/// `RELEASE_A` of the 2026 album `ALBUM_A`, credited to `PERSON_PRIMARY`,
/// with `TRACK_A` (1 s) then `TRACK_B` (2.5 s), each a whole FLAC file.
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
    (db, folder, records)
}

async fn read(db: &bae_store::Store) -> super::ReleaseAsStatedRow {
    db.read_row(ReleaseAsStatedParams { release: RELEASE_A.to_string() }).await.unwrap()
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

/// A release with a cover states its cover's version.
#[tokio::test]
async fn a_release_with_a_cover_states_its_version() {
    let (db, _folder, records) = release().await;
    records.write_cover(test_cover(RELEASE_A, b"cover")).await.unwrap();

    assert!(read(&db).await.held.cover_version.is_some());
}
