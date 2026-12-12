//! Names order in the device's language, and a change of language reorders
//! the lists a person is looking at.

use crate::*;
use bae_records::test_fixtures::album_listing::*;
use bae_records::test_fixtures::test_records;

async fn retitle(db: &Store, titles: [&str; 3]) {
    for (album, title) in [ALBUM_ONE, ALBUM_TWO, ALBUM_THREE].into_iter().zip(titles) {
        test_records(db).rename_album_for_test(album, title).await.unwrap();
    }
}

#[tokio::test]
async fn the_storage_manager_and_links_follow_the_albums_language() {
    let (db, _tmp) = listed_db(crate::TEST_SCHEMA).await;
    retitle(&db, ["Öl", "Zebra", "Åke"]).await;
    test_records(&db).set_sort_language("sv").await.unwrap();
    let by_title = db.read_rows(crate::name_keys::ListingAlbumsByTitleParams {}).await.unwrap();
    let linked = db
        .read_rows(crate::name_keys::PersonLinkAlbumsByTitleParams {
            artist: "4309b580-a6bf-455e-92ea-ec58ee7129e7".into(),
        })
        .await
        .unwrap();
    let ordered: (Vec<String>, Vec<String>) = (
        by_title.into_iter().map(|row| row.album_id).collect(),
        linked.into_iter().map(|row| row.album_id).collect(),
    );
    assert_eq!(ordered.0, [ALBUM_TWO, ALBUM_THREE, ALBUM_ONE]);
    assert_eq!(ordered.1, [ALBUM_TWO, ALBUM_THREE]);
}

#[tokio::test]
async fn keys_written_with_other_collation_data_are_written_again_when_a_library_opens() {
    let (db, _tmp) = listed_db(crate::TEST_SCHEMA).await;
    let records = test_records(&db);
    records.settle_name_keys().await.unwrap();
    // Keys of an earlier build's data: another key, under the data version
    // that build wrote.
    records.age_name_keys_for_test().await.unwrap();
    LibraryViews::new(db.clone()).plant_keys_of_earlier_data().await.unwrap();

    records.settle_name_keys().await.unwrap();

    let keys = db.read_row(crate::name_keys::KeysOtherThanUndeterminedParams {}).await.unwrap();
    assert_eq!(keys.stale_titles, 0, "every title key is the current data's");
    assert_eq!(keys.stale_names, 0, "every artist name key is the current data's");
    assert_eq!(keys.stale_links, 0, "every album link's artist key is the current data's");
    assert_eq!(keys.data_version, bae_util::name_key::DATA_VERSION);
}
