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

/// A listed album of Discogs is read from discogs.com whatever is switched on,
/// so a read with no key says that Discogs needs one, also where the person
/// switched Discogs off.
#[tokio::test]
async fn a_listed_discogs_album_read_without_a_key_needs_one() {
    let fakes = FakeCatalogs::offline();
    let off = crate::sources::AskedSources::new(Vec::new(), Vec::new());
    let session = CatalogSession::with_sources(None, off, fakes.providers());
    let class = CallClass::of_work(CallPriority::Background, fakes.providers().new_work());

    for key in ["42".to_string(), "7".to_string()]
        .into_iter()
        .zip([ListedAlbumKey::DiscogsRelease, ListedAlbumKey::DiscogsMaster])
        .map(|(id, listed)| listed(id))
    {
        let read = session.read_listed_album(&key, class).await;

        assert!(matches!(read, Err(CatalogError::DiscogsNotConfigured)), "{key:?}: {read:?}");
    }
}

/// The release group's earliest official release is read, before an earlier one that is not
/// official and before one with no date.
#[tokio::test]
async fn a_release_group_reads_its_earliest_official_release() {
    let fakes = FakeCatalogs::offline();
    let releases = serde_json::json!({ "release-count": 4, "releases": [
        release("promotion", "Promotion", "1969"),
        release("undated", "Official", ""),
        release("reissue", "Official", "1990-02-01"),
        release("first", "Official", "1975"),
    ] });
    fakes.seed_group_releases(GROUP, 0, releases.to_string());

    let chosen = chosen(&fakes, GROUP).await.expect("the releases answer");

    assert_eq!(chosen, LookupRef::new(LookupCatalog::MusicBrainz, "first"));
}

/// A group with more releases than one page answers is read page by page.
#[tokio::test]
async fn a_release_group_reads_an_earlier_release_on_its_second_page() {
    let fakes = FakeCatalogs::offline();
    let first = serde_json::json!({ "release-count": 2, "releases": [
        release("reissue", "Official", "1990-02-01"),
    ] });
    let second = serde_json::json!({ "release-count": 2, "releases": [
        release("first", "Official", "1975"),
    ] });
    fakes.seed_group_releases(GROUP, 0, first.to_string());
    fakes.seed_group_releases(GROUP, 1, second.to_string());

    let chosen = chosen(&fakes, GROUP).await.expect("both pages answer");

    assert_eq!(chosen, LookupRef::new(LookupCatalog::MusicBrainz, "first"));
}

/// The page keeps what it reads for good, so a release with an untitled track is not read.
#[tokio::test]
async fn a_release_with_an_untitled_track_fails_the_read() {
    let fakes = FakeCatalogs::offline();
    let group = serde_json::json!({ "release-count": 1, "releases": [
        release("untitled", "Official", "1975"),
    ] });
    fakes.seed_group_releases(GROUP, 0, group.to_string());
    let document = crate::test_releases::mb_release_with_works(
        "untitled",
        "lacked",
        &["Track One", ""],
        &[1_000, 2_000],
    );
    fakes.seed_musicbrainz_release("untitled", document.to_string());
    let class = CallClass::of_work(CallPriority::Background, fakes.providers().new_work());

    let read = session(&fakes).read_listed_album(&ListedAlbumKey::of(GROUP), class).await;

    assert!(
        matches!(read, Err(CatalogError::SourceData { ref detail, .. }) if detail.contains("no title")),
        "{:?}",
        read.map(|_| "read")
    );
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
