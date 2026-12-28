//! A lacked album's page is kept from the release it was read from, with its people as artists
//! of the library.

use super::*;
use crate::test_fixtures::library::RecordsFixture;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::fake_catalogs::FakeCatalogs;
use bae_catalogs::listed_albums::ListedAlbumKey;
use bae_catalogs::providers::CatalogSession;
use bae_catalogs::rate_limiter::{CallClass, CallPriority};

pub(crate) const GROUP: &str = "0c4a9f9c-1111-4222-8333-944455556666";
const RELEASE: &str = "0c4a9f9c-7777-4222-8333-944455556666";

/// The release of an album with two tracks, each performing its own work with its own
/// composer, credited to "Artist Name".
async fn release() -> SourceRelease {
    let fakes = FakeCatalogs::offline();
    seed_release(&fakes);
    let session = CatalogSession::new(None, vec![LookupCatalog::MusicBrainz], fakes.providers());
    let class = CallClass::of_work(CallPriority::Background, fakes.providers().new_work());
    session.read_listed_album(&ListedAlbumKey::of(GROUP), class).await.expect("the release answers")
}

/// MusicBrainz answers the group [`GROUP`] and its one release.
pub(crate) fn seed_release(fakes: &FakeCatalogs) {
    seed_release_without_its_group(fakes);
    seed_release_group(fakes);
}

/// The release group's own page, which a complete read of the release asks for.
pub(crate) fn seed_release_group(fakes: &FakeCatalogs) {
    let group = serde_json::json!({ "id": GROUP, "title": "Album Title" });
    fakes.seed_musicbrainz_release_group(GROUP, group.to_string());
}

/// The release [`seed_release`] seeds, where the catalog does not answer for its group.
pub(crate) fn seed_release_without_its_group(fakes: &FakeCatalogs) {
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
    let releases = serde_json::json!({
        "release-count": 1,
        "releases": [{ "id": RELEASE, "status": "Official" }],
    });
    fakes.seed_group_releases(GROUP, 0, releases.to_string());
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
    // The album's artist, and each track's composer as a role.
    assert_eq!(rows.credits, 3);
    // The library's artist, the release's "Artist Name", which its MusicBrainz id sets
    // apart from the library's, and the two composers.
    assert_eq!(rows.people, 4);
}
