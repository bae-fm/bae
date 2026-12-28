use super::*;
use crate::fake_catalogs::FakeCatalogs;
use crate::providers::CatalogSession;
use crate::rate_limiter::CallPriority;
use std::sync::Arc;

const GROUP: &str = "0c4a9f9c-1111-4222-8333-944455556666";

fn session(fakes: &FakeCatalogs) -> CatalogSession {
    CatalogSession::new(
        Some(Arc::new(fakes.discogs_client("test-discogs-token"))),
        vec![LookupCatalog::MusicBrainz, LookupCatalog::Discogs],
        fakes.providers(),
    )
}

async fn chosen(fakes: &FakeCatalogs, item_id: &str) -> Result<LookupRef, CatalogError> {
    let session = session(fakes);
    let class = CallClass::of_work(CallPriority::Background, fakes.providers().new_work());
    session.release_of_listed_album(&ListedAlbumKey::of(item_id), class).await
}

fn release(id: &str, status: &str, date: &str) -> serde_json::Value {
    serde_json::json!({ "id": id, "status": status, "date": date })
}

/// The release group's earliest official release is read, before an earlier one that is not
/// official and before one with no date.
#[tokio::test]
async fn a_release_group_reads_its_earliest_official_release() {
    let fakes = FakeCatalogs::offline();
    let releases = serde_json::json!({ "releases": [
        release("promotion", "Promotion", "1969"),
        release("undated", "Official", ""),
        release("reissue", "Official", "1990-02-01"),
        release("first", "Official", "1975"),
    ] });
    fakes.seed_group_releases(GROUP, releases.to_string());

    let chosen = chosen(&fakes, GROUP).await.expect("the releases answer");

    assert_eq!(chosen, LookupRef::new(LookupCatalog::MusicBrainz, "first"));
}

#[tokio::test]
async fn a_master_reads_its_main_release() {
    let fakes = FakeCatalogs::offline();
    let master = r#"{"id":510005,"title":"Album Title","year":1982,"main_release":510006}"#;
    fakes.seed_discogs_master("510005", master.to_string());

    let chosen = chosen(&fakes, "master:510005").await.expect("the master answers");

    assert_eq!(chosen, LookupRef::new(LookupCatalog::Discogs, "510006"));
}

#[tokio::test]
async fn a_discogs_release_reads_itself() {
    let chosen = chosen(&FakeCatalogs::offline(), "release:12").await.expect("no call is made");

    assert_eq!(chosen, LookupRef::new(LookupCatalog::Discogs, "12"));
}
