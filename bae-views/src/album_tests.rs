//! A release's catalog records as the views' tests read them.

use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::*;
use bae_store::test_fixtures::temp_db;

/// A release reports no catalog records until the test writes one, and
/// reports the record after.
#[tokio::test]
async fn a_release_says_whether_a_catalog_describes_it() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let records = test_records(&db);
    RecordsFixture::new()
        .artist(PERSON_ALBUM, "Album Artist A")
        .album(ALBUM_A, "Album Title A", None, &[PERSON_ALBUM])
        .release(ALBUM_A, RELEASE_A)
        .tracks(RELEASE_A, &[(TRACK_A, "Track A")])
        .write(&records)
        .await;
    let shown = async || records.find_editor_release(RELEASE_A).await.unwrap().unwrap().detail;

    let before = shown().await;
    records
        .insert_release_records(
            RELEASE_A,
            &[bae_catalogs::records::ReleaseRecord::album(
                &bae_catalogs::records::MetadataRef::new(
                    bae_catalogs::catalog::Catalog::MusicBrainz,
                    "group-a",
                )
                .unwrap(),
            )],
        )
        .await
        .unwrap();
    let after = shown().await;

    assert_eq!(before.records.len(), 0);
    assert_eq!(after.records.len(), 1);
}
