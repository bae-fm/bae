//! A lacked album's page is kept from the release it was read from, with its people as artists
//! of the library.

use super::*;
use crate::test_fixtures::library::RecordsFixture;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::fake_catalogs::FakeCatalogs;
use bae_catalogs::listed_albums::ListedAlbumKey;
use bae_catalogs::providers::CatalogSession;
use bae_catalogs::rate_limiter::{CallClass, CallPriority};

const GROUP: &str = "0c4a9f9c-1111-4222-8333-944455556666";
const RELEASE: &str = "0c4a9f9c-7777-4222-8333-944455556666";

/// The release of an album with two tracks, each performing its own work with its own
/// composer, credited to "Artist Name".
async fn release() -> SourceRelease {
    let fakes = FakeCatalogs::offline();
    let mut document = bae_catalogs::test_releases::mb_release_with_works(
        RELEASE,
        "lacked",
        &["Track One", "Track Two"],
        &[1_000, 2_000],
    );
    document["release-group"] = serde_json::json!({ "id": GROUP, "title": "Album Title" });
    for (number, track) in (1..).zip(document["media"][0]["tracks"].as_array_mut().unwrap()) {
        track["recording"]["relations"][1]["work"]["relations"] = serde_json::json!([{
            "target-type": "artist",
            "type": "composer",
            "artist": {
                "id": format!("lacked-composer-{number}"),
                "name": format!("Composer Name {number}"),
            },
        }]);
    }
    fakes.seed_musicbrainz_release(RELEASE, document.to_string());
    fakes.seed_group_releases(
        GROUP,
        serde_json::json!({ "releases": [{ "id": RELEASE, "status": "Official" }] }).to_string(),
    );
    let session = CatalogSession::new(None, vec![LookupCatalog::MusicBrainz], fakes.providers());
    let class = CallClass::of_work(CallPriority::Background, fakes.providers().new_work());
    session.read_listed_album(&ListedAlbumKey::of(GROUP), class).await.expect("the release answers")
}

#[tokio::test]
async fn a_lacked_album_is_kept_once_with_its_people() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    RecordsFixture::new().artist("artist-1", "Artist Name").write(&records).await;
    let release = release().await;
    assert!(!records.lacked_album_kept(GROUP).await.unwrap());

    records.save_lacked_album(GROUP, release.clone()).await.unwrap();
    records.save_lacked_album(GROUP, release).await.unwrap();

    assert!(records.lacked_album_kept(GROUP).await.unwrap());
    let rows = records.store.read_row(LackedRowsParams {}).await.unwrap();
    assert_eq!((rows.tracks, rows.works, rows.writers), (2, 2, 2));
    // The album's artist, and each track's composer as a role: three credits and the two
    // composers of the works, who are the same two artists.
    assert!(rows.credits >= 3, "{}", rows.credits);
    assert_eq!(rows.people, 4);
}
