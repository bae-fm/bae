//! What the service refuses: what it doesn't have, what it doesn't support,
//! what it fails at, and requests over the limit.

mod common;

use bae_catalog_job::CatalogName;
use bae_catalogs::discogs::client::Discogs;
use bae_catalogs::discogs::client::DiscogsClient;
use bae_catalogs::musicbrainz::{MusicBrainz, MusicBrainzError};
use bae_catalogs::rate_limiter::CallClass;
use common::{mbid, Kind, MusicBrainzData, Test};
use std::sync::Arc;
use std::time::Duration;

const RELEASE: &str = r#"<release id="1"><artists><artist><id>1</id><name>Artist</name></artist></artists><title>Title</title><released>2000</released></release>"#;

fn one_release() -> MusicBrainzData {
    let mut data = MusicBrainzData::default();
    data.artist(1, "Artist Alpha");
    data.label(1, "Label Records");
    data.release(1, "Album Title", 1, 1, "");
    data
}

async fn published() -> Test {
    let test = Test::start().await;
    test.publish_musicbrainz(&one_release()).await;
    test.publish_discogs("", RELEASE).await;
    test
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

#[tokio::test]
async fn what_the_service_does_not_support_is_a_bad_request() {
    let test = published().await;
    let release = mbid(Kind::Release, 1);
    for path in [
        "/ws/2/artist/00000003-0000-4000-8000-000000000001".to_string(),
        "/ws/2/release?query=date%3A1999".to_string(),
        "/ws/2/release?query=label%3A%22a%22%20OR%20label%3A%22b%22".to_string(),
        "/ws/2/release?barcode=1".to_string(),
        "/ws/2/recording?query=artist%3Aa".to_string(),
        format!("/ws/2/release/{release}?inc=ratings"),
        format!("/ws/2/release/{release}?fmt=xml"),
        "/ws/2/url?resource=https%3A%2F%2Fexample.com%2F".to_string(),
        "/artists/1".to_string(),
        "/database/search?type=release&year=1999&q=a".to_string(),
        "/database/search?type=artist&q=a".to_string(),
        "/database/search?type=release".to_string(),
        "/releases/1?curr_abbr=USD".to_string(),
    ] {
        let (status, _, body) = test.ask(&path).await;
        assert_eq!(status, 400, "{path}: {body}");
    }
}

#[tokio::test]
async fn a_missing_file_is_a_failure_and_never_an_absence() {
    let test = published().await;
    for prefix in ["v1/musicbrainz/", "v1/discogs/"] {
        let documents: Vec<String> = test
            .keys(common::PRIMARY, prefix)
            .into_iter()
            .filter(|key| key.ends_with("/documents.0"))
            .collect();
        test.cloud
            .objects
            .lock()
            .unwrap()
            .remove(&(common::PRIMARY.to_string(), documents[0].clone()));
    }
    for path in [format!("/ws/2/release/{}", mbid(Kind::Release, 1)), "/releases/1".to_string()] {
        let (status, headers, _) = test.ask(&path).await;
        assert_eq!(status, 500, "{path}");
        assert!(headers.get("x-ratelimit-zone").is_none(), "{path}");
    }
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
