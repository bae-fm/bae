//! The page of a work the library lacks, once bae keeps what MusicBrainz says of the work.

use super::subscribe_lacked_work;
use crate::types::{BridgeLackedWork, BridgeLackedWorkContent};
use bae_bridge_shared::BridgePersonLink;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::fake_catalogs::FakeCatalogs;
use bae_catalogs::providers::CatalogSession;
use bae_catalogs::rate_limiter::{CallClass, CallPriority};
use bae_store::test_fixtures::temp_db;

const WORK: &str = "0c4a9f9c-2222-4222-8333-944455556666";
const PART: &str = "0c4a9f9c-3333-4222-8333-944455556666";

async fn next(
    live: &mut coven::ReconfigurableLiveQuery<
        Option<String>,
        Option<BridgeLackedWork>,
        bae_store::DbError,
    >,
) -> Option<BridgeLackedWork> {
    live.next_inline().await.expect("the query stays open").result.expect("the query reads")
}

/// A kept page has the work's type, its writers as people with pages, its parts and its
/// link to MusicBrainz.
#[tokio::test]
async fn a_kept_page_has_the_works_type_writers_and_parts() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let fakes = FakeCatalogs::offline();
    let document = serde_json::json!({
        "id": WORK,
        "title": "Work Title",
        "type": "Suite",
        "relations": [
            {
                "target-type": "artist",
                "type": "composer",
                "artist": { "id": "mb-artist-1", "name": "Artist Name" },
            },
            {
                "target-type": "work",
                "type": "parts",
                "direction": "forward",
                "work": { "id": PART, "title": "First Part" },
            },
        ],
    });
    fakes.seed_listed_work(WORK, document.to_string());
    let session = CatalogSession::new(None, vec![LookupCatalog::MusicBrainz], fakes.providers());
    let class = CallClass::of_work(CallPriority::Background, fakes.providers().new_work());
    let work = session.read_listed_work(WORK, class).await.expect("the work answers");
    let mut live = subscribe_lacked_work(&db);
    live.requests().set(Some(WORK.to_string())).unwrap();
    assert_eq!(next(&mut live).await, None, "nothing names the work yet");

    records.save_lacked_work(WORK, work).await.unwrap();

    let page = next(&mut live).await.expect("the page is kept");
    assert_eq!(page.title, "Work Title");
    assert_eq!(page.musicbrainz_url.as_str(), format!("https://musicbrainz.org/work/{WORK}"));
    let BridgeLackedWorkContent::Kept { work } = page.content else {
        panic!("a kept page: {:?}", page.content);
    };
    assert_eq!(work.work_type.as_deref(), Some("Suite"));
    let [writer] = work.writers.as_slice() else { panic!("one writer: {:?}", work.writers) };
    assert_eq!(writer.name, "Artist Name");
    // The library credits them on nothing, so they have an artist's page.
    assert!(matches!(writer.link, BridgePersonLink::Artist { .. }), "{:?}", writer.link);
    let [part] = work.parts.as_slice() else { panic!("one part: {:?}", work.parts) };
    assert_eq!(part.title, "First Part");
    assert_eq!(part.page, bae_bridge_shared::BridgeWorkPage::Lacked { work_key: PART.to_string() });
}
