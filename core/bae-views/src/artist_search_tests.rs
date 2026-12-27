//! Which of the people a catalog found the library doesn't hold.

use crate::*;
use bae_catalogs::artist_search::ShownCatalogPeople;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::test_records;
use bae_store::test_fixtures::temp_db;
use bae_util::test_channels::HANG_GUARD;

const FIRST: &str = "1a7c1f53-6d0e-4f43-9a52-0c3f3a9f0a01";
const SECOND: &str = "2b8d2a64-7e1f-4a54-8b63-1d4a4b0a1b02";

/// The unheld people read answers the people asked about whose record no
/// library artist links, in the order asked, and follows a write that gives
/// an artist one of the records.
#[tokio::test]
async fn the_unheld_people_read_follows_the_artists_that_link_them() {
    use bae_catalogs::artist_search::{CatalogArtistMatch, CatalogPerson, CatalogSays};
    use bae_catalogs::catalog::LookupCatalog;
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    RecordsFixture::new()
        .artist(FIRST, "Artist Name A")
        .catalog_ids(FIRST, Some("d-1"), Some("mb-1"))
        .write(&test_records(&db))
        .await;
    let views = LibraryViews::new(db.clone());
    let person = |catalog, record: &str| CatalogPerson {
        catalog,
        found: CatalogArtistMatch {
            record_id: record.to_string(),
            name: "Artist Name".to_string(),
            says: CatalogSays::Discogs { thumbnail: None },
        },
    };
    let asked = vec![
        person(LookupCatalog::MusicBrainz, "mb-1"),
        person(LookupCatalog::MusicBrainz, "mb-2"),
        person(LookupCatalog::Discogs, "d-1"),
        person(LookupCatalog::Discogs, "d-9"),
    ];
    let mut query = views.subscribe_unheld_catalog_people();
    query.requests().set(asked.clone()).unwrap();
    let mut event = query.next_inline().await.unwrap();
    while event.request != asked {
        event = query.next_inline().await.unwrap();
    }
    assert_eq!(
        event.result.unwrap(),
        ShownCatalogPeople {
            people: vec![
                person(LookupCatalog::MusicBrainz, "mb-2"),
                person(LookupCatalog::Discogs, "d-9"),
            ],
            from_discogs: true,
        }
    );

    RecordsFixture::new()
        .artist(SECOND, "Artist Name B")
        .catalog_ids(SECOND, None, Some("mb-2"))
        .write(&test_records(&db))
        .await;
    let unheld = tokio::time::timeout(HANG_GUARD, query.next_inline())
        .await
        .expect("an artist linking an asked record wakes the read")
        .unwrap()
        .result
        .unwrap();
    assert_eq!(
        unheld,
        ShownCatalogPeople {
            people: vec![person(LookupCatalog::Discogs, "d-9")],
            from_discogs: true,
        }
    );
}
