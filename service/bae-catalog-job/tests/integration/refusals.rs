//! What the service refuses: what it doesn't have, what it doesn't support,
//! what it fails at, and requests over the limit.

use crate::common::{mbid, Kind, MusicBrainzData, Objects, Test};
use bae_catalog_job::CatalogName;
use bae_catalogs::discogs::client::Discogs;
use bae_catalogs::discogs::client::DiscogsClient;
use bae_catalogs::musicbrainz::{MusicBrainz, MusicBrainzError};
use bae_catalogs::rate_limiter::CallClass;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::OnceCell;

const RELEASE: &str = r#"<release id="1"><artists><artist><id>1</id><name>Artist</name></artist></artists><title>Title</title><released>2000</released></release>"#;

fn one_release() -> MusicBrainzData {
    let mut data = MusicBrainzData::default();
    data.artist(1, "Artist Alpha");
    data.label(1, "Label Records");
    data.release(1, "Album Title", 1, 1, "");
    data.listed_artist(1);
    data
}

/// The data, published once for this file's tests.
static PUBLISHED: OnceCell<Objects> = OnceCell::const_new();

async fn published() -> Test {
    let objects = PUBLISHED.get_or_init(|| async {
        let test = Test::start().await;
        test.publish_musicbrainz(&one_release()).await;
        test.publish_discogs("", RELEASE).await;
        test.objects()
    });
    Test::over(objects.await).await
}

#[tokio::test]
async fn what_the_data_lacks_is_not_found() {
    let test = published().await;
    let missing = test
        .musicbrainz()
        .lookup_release_by_id(&mbid(Kind::Release, 9), CallClass::REQUESTED)
        .await;
    assert!(matches!(missing, Err(MusicBrainzError::NotFound(_))), "{missing:?}");
}

/// A test for each request the service doesn't support: it gets a 400.
macro_rules! refuses {
    ($($test:ident: $path:expr,)*) => {$(
        #[tokio::test]
        async fn $test() {
            let (status, _, body) = published().await.ask($path).await;
            assert_eq!(status, 400, "{body}");
        }
    )*};
}

refuses! {
    an_artist_look_up_with_no_include_is_refused:
        "/ws/2/artist/00000003-0000-4000-8000-000000000001",
    a_search_field_the_service_lacks_is_refused: "/ws/2/release?query=date%3A1999",
    clauses_joined_by_or_are_refused: "/ws/2/release?query=label%3A%22a%22%20OR%20label%3A%22b%22",
    a_browse_is_refused: "/ws/2/release?barcode=1",
    a_recording_search_but_by_isrc_is_refused: "/ws/2/recording?query=artist%3Aa",
    an_include_the_service_lacks_is_refused:
        "/ws/2/release/00000001-0000-4000-8000-000000000001?inc=ratings",
    xml_is_refused: "/ws/2/release/00000001-0000-4000-8000-000000000001?fmt=xml",
    a_page_outside_discogs_is_refused: "/ws/2/url?resource=https%3A%2F%2Fexample.com%2F",
    a_discogs_path_the_service_lacks_is_refused: "/labels/1",
    a_search_by_year_is_refused: "/database/search?type=release&year=1999&q=a",
    a_search_of_labels_is_refused: "/database/search?type=label&q=a",
    a_search_that_names_no_field_is_refused: "/database/search?type=release",
    a_search_of_blank_fields_alone_is_refused:
        "/ws/2/release?fmt=json&query=label%3A%22%22%20AND%20barcode%3A",
    a_parameter_the_service_lacks_is_refused: "/releases/1?curr_abbr=USD",
}

/// Remove the first piece of `catalog`'s documents, and ask `path`, which reads
/// it.
async fn a_missing_file_fails(catalog: &str, path: &str) {
    let test = published().await;
    let documents = test
        .keys(crate::common::PRIMARY, &format!("v1/{catalog}/"))
        .into_iter()
        .find(|key| key.ends_with("/documents.0"))
        .expect("a documents file");
    test.cloud.objects.lock().unwrap().remove(&(crate::common::PRIMARY.to_string(), documents));

    let (status, headers, _) = test.ask(path).await;

    assert_eq!(status, 500);
    assert!(headers.get("x-ratelimit-zone").is_none());
}

#[tokio::test]
async fn a_missing_musicbrainz_file_is_a_failure_and_never_an_absence() {
    a_missing_file_fails("musicbrainz", "/ws/2/release/00000001-0000-4000-8000-000000000001").await;
}

#[tokio::test]
async fn a_missing_discogs_file_is_a_failure_and_never_an_absence() {
    a_missing_file_fails("discogs", "/releases/1").await;
}

/// The text kept of a failure names no part of the request that met it.
#[tokio::test]
async fn a_failure_keeps_none_of_the_words_a_request_asked() {
    let test = published().await;
    let keys = test
        .keys(crate::common::PRIMARY, "v1/musicbrainz/")
        .into_iter()
        .find(|key| key.ends_with("/keys.0"))
        .expect("a keys file");
    test.cloud.objects.lock().unwrap().remove(&(crate::common::PRIMARY.to_string(), keys));

    let (status, _, _) =
        test.ask("/ws/2/release?fmt=json&query=release%3A%28%2B%22zyxword%22%29").await;

    assert_eq!(status, 500);
    let faults = test.cloud.faults.lock().unwrap().join("\n");
    assert!(faults.contains("keys.0"), "{faults}");
    assert!(!faults.contains("zyxword"), "{faults}");
}

/// A check names a version in a header, which anyone may send, so its failure
/// is the sender's to report.
#[tokio::test]
async fn a_failed_check_keeps_no_text_of_what_it_named() {
    let test = published().await;

    let response = reqwest::Client::new()
        .get(format!("{}/releases/1", test.origin))
        .header("x-bae-mirror-check", "primary/zyxword")
        .send()
        .await
        .unwrap();

    assert_eq!(response.status(), 500);
    assert_eq!(*test.cloud.faults.lock().unwrap(), Vec::<String>::new());
}

#[tokio::test]
async fn a_request_but_get_is_refused() {
    let test = published().await;

    let response =
        reqwest::Client::new().post(format!("{}/releases/1", test.origin)).send().await.unwrap();

    assert_eq!(response.status(), 400);
}

#[tokio::test]
async fn musicbrainz_waits_as_told_over_the_limit_and_gets_its_answer() {
    let test = published().await;
    test.cloud.over_limit.lock().unwrap().insert(CatalogName::MusicBrainz, 1);
    let (http, clock) = test.http();
    let musicbrainz = MusicBrainz::for_test(http);

    musicbrainz.lookup_release_by_id(&mbid(Kind::Release, 1), CallClass::REQUESTED).await.unwrap();
    assert_eq!(clock.waited(), [Duration::from_secs(10)]);
}

#[tokio::test]
async fn discogs_waits_as_told_over_the_limit_and_gets_its_answer() {
    let test = published().await;
    test.cloud.over_limit.lock().unwrap().insert(CatalogName::Discogs, 1);
    let (http, clock) = test.http();
    let discogs = DiscogsClient::new(Arc::new(Discogs::for_test(http)), "no-key".to_string());

    discogs.get_release("1", CallClass::REQUESTED).await.unwrap();
    assert_eq!(clock.waited(), [Duration::from_secs(10)]);
}
