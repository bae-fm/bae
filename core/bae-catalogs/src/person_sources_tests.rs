use super::*;
use crate::catalog::LookupCatalog;
use crate::discogs::client::Discogs;
use crate::discogs::client::DiscogsClient;
use crate::fake_catalogs::FakeCatalogs;
use crate::providers::CatalogSession;
use crate::test_fixtures::routed_server;
use bae_util::http::Http;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_host::FakeHost;
use std::sync::Arc;
use tokio::sync::watch;

fn http_over(origin: &str) -> Http {
    Http::for_test()
        .serve("musicbrainz.org", origin)
        .serve("api.discogs.com", origin)
        .serve("www.wikidata.org", origin)
        .serve("en.wikipedia.org", origin)
        .serve("de.wikipedia.org", origin)
}

const MB_ARTIST: &str = r#"{
  "id": "mb-1", "name": "Test Person", "annotation": "MusicBrainz says so.",
  "aliases": [{ "name": "T. Person" }],
  "relations": [
    { "type": "wikidata", "url": { "resource": "https://www.wikidata.org/wiki/Q42" } },
    { "type": "official homepage", "url": { "resource": "https://example.test/home" } }
  ]
}"#;

const DISCOGS_ARTIST: &str = r#"{
  "id": 7, "name": "Test Person (2)", "profile": "Discogs says so.",
  "urls": ["https://example.test/discogs-link"],
  "namevariations": ["Testy"],
  "images": [{ "type": "primary", "uri": "https://img.example.test/one.jpg" }]
}"#;

const WIKIDATA_ITEM: &str = r#"{"entities":{"Q42":{"type":"item","id":"Q42",
  "claims":{"P18":[{"mainsnak":{"snaktype":"value","property":"P18",
    "datavalue":{"value":"Test Picture.jpg","type":"string"},"datatype":"commonsMedia"},
    "type":"statement","rank":"normal"}]},
  "sitelinks":{"enwiki":{"site":"enwiki","title":"Test Person","badges":[]},
               "dewiki":{"site":"dewiki","title":"Testperson","badges":[]}}}}}"#;

const SUMMARY: &str = r#"{"title":"Test Person","extract":"Wikipedia says so.",
  "content_urls":{"desktop":{"page":"https://en.wikipedia.org/wiki/Test_Person"}}}"#;

/// A session asking both catalogs' own services.
fn official_session(providers: &Providers, discogs: Option<Arc<DiscogsClient>>) -> CatalogSession {
    CatalogSession::new(
        discogs,
        vec![LookupCatalog::MusicBrainz, LookupCatalog::Discogs],
        providers.clone(),
    )
}

fn request(musicbrainz: bool, discogs: bool) -> PersonSourcesRequest {
    PersonSourcesRequest {
        musicbrainz: musicbrainz.then(|| "mb-1".to_string()),
        discogs: discogs.then(|| "7".to_string()),
        languages: vec!["en".to_string(), "fr".to_string()],
    }
}

/// Ask the sources of `request`, returning the states once every source has
/// answered.
async fn ask(
    providers: &Providers,
    discogs: Option<&Arc<DiscogsClient>>,
    request: PersonSourcesRequest,
) -> SourcesSnapshot {
    let (states, _watch) = watch::channel(SourcesSnapshot::asking(&request));
    let session = official_session(providers, discogs.cloned());
    tokio::time::timeout(
        std::time::Duration::from_secs(20),
        session.ask_person_sources(request, &states, CallClass::REQUESTED),
    )
    .await
    .expect("the sources finish");
    let last = states.borrow().clone();
    assert!(last.sources.iter().all(|(_, state)| *state != SourceState::Asking));
    last
}

fn answered(snapshot: &SourcesSnapshot, source: FetchedSource) -> SourceValues {
    match snapshot.sources.iter().find(|(known, _)| *known == source).unwrap() {
        (_, SourceState::Answered(values)) => values.clone(),
        (_, state) => panic!("{source:?} did not answer: {state:?}"),
    }
}

/// A source's blank bio is no bio, so no reader sees one.
#[tokio::test]
async fn a_blank_bio_is_no_bio() {
    let origin = routed_server(vec![
        ("/ws/2/artist/mb-1", 200, MB_ARTIST.to_string()),
        ("/artists/7", 200, DISCOGS_ARTIST.replace("Discogs says so.", "")),
        ("Special:EntityData/Q42", 200, WIKIDATA_ITEM.to_string()),
        ("/summary/Test_Person", 200, SUMMARY.replace("Wikipedia says so.", "  ")),
    ])
    .await;
    let http = http_over(&origin);
    let providers = FakeCatalogs::over(http.clone()).providers();
    let discogs = Arc::new(DiscogsClient::new(Arc::new(Discogs::for_test(http)), "token".into()));
    let last = ask(&providers, Some(&discogs), request(true, true)).await;
    assert!(answered(&last, FetchedSource::Discogs).bios.is_empty());
    assert!(answered(&last, FetchedSource::Wikipedia).bios.is_empty());
}

/// A source's blank name is no name.
#[tokio::test]
async fn a_blank_name_is_no_name() {
    let origin = routed_server(vec![
        ("/ws/2/artist/mb-1", 200, MB_ARTIST.replace("Test Person", "  ")),
        ("/artists/7", 200, DISCOGS_ARTIST.replace("Test Person (2)", " ")),
    ])
    .await;
    let http = http_over(&origin);
    let providers = FakeCatalogs::over(http.clone()).providers();
    let discogs = Arc::new(DiscogsClient::new(Arc::new(Discogs::for_test(http)), "token".into()));
    let last = ask(&providers, Some(&discogs), request(true, true)).await;
    assert_eq!(answered(&last, FetchedSource::MusicBrainz).name, None);
    assert_eq!(answered(&last, FetchedSource::Discogs).name, None);
}

/// While MusicBrainz turns everyone away, the states say it is busy, and
/// stop saying it once it answers.
#[tokio::test]
async fn the_states_say_musicbrainz_is_busy_until_it_answers() {
    const ARTIST: &str = "/ws/2/artist/mb-1";
    let host = FakeHost::start().await;
    host.reroute_with_headers(ARTIST, 503, "x-ratelimit-zone: global\r\nretry-after: 1\r\n");
    host.route("Special:EntityData/Q42", 200, WIKIDATA_ITEM);
    host.route("/summary/Test_Person", 200, SUMMARY);
    host.hold(ARTIST);
    let providers = FakeCatalogs::over(http_over(host.base_url())).providers();
    let asked = request(true, false);
    let (states, mut watch) = watch::channel(SourcesSnapshot::asking(&asked));
    let session = official_session(&providers, None);
    let asking = session.ask_person_sources(asked, &states, CallClass::REQUESTED);
    let answering = async {
        // The first refusal begins the row, and the second goes on with it.
        host.wait_for_request(ARTIST, 1).await;
        host.let_one_through();
        host.wait_for_request(ARTIST, 2).await;
        watch.wait_for(|snapshot| snapshot.musicbrainz_busy).await.unwrap();
        host.reroute(ARTIST, 200, MB_ARTIST);
        host.release();
        watch.wait_for(|snapshot| !snapshot.musicbrainz_busy).await.unwrap();
    };
    tokio::time::timeout(HANG_GUARD, async { tokio::join!(asking, answering) })
        .await
        .expect("the sources finish");
    let last = states.borrow();
    assert!(!last.musicbrainz_busy);
    assert_eq!(answered(&last, FetchedSource::MusicBrainz).name.as_deref(), Some("Test Person"));
}

/// The first pull names every source of the linked records as still asking;
/// the last gives each what it says, the Wikipedia pages in the languages
/// asked that the person has, and the Commons picture.
#[tokio::test]
async fn each_linked_source_answers_with_its_values() {
    let origin = routed_server(vec![
        ("/ws/2/artist/mb-1", 200, MB_ARTIST.to_string()),
        ("/artists/7", 200, DISCOGS_ARTIST.to_string()),
        ("Special:EntityData/Q42", 200, WIKIDATA_ITEM.to_string()),
        ("/summary/Test_Person", 200, SUMMARY.to_string()),
    ])
    .await;
    let http = http_over(&origin);
    let providers = FakeCatalogs::over(http.clone()).providers();
    let discogs = Arc::new(DiscogsClient::new(Arc::new(Discogs::for_test(http)), "token".into()));
    let asked = request(true, true);

    let first = SourcesSnapshot::asking(&asked);
    assert_eq!(
        first.sources.iter().map(|(source, state)| (*source, state.clone())).collect::<Vec<_>>(),
        [
            (FetchedSource::MusicBrainz, SourceState::Asking),
            (FetchedSource::Discogs, SourceState::Asking),
            (FetchedSource::Wikipedia, SourceState::Asking),
            (FetchedSource::Commons, SourceState::Asking),
        ]
    );
    let last = ask(&providers, Some(&discogs), asked).await;
    assert_eq!(last.sources.len(), 4);

    let musicbrainz = answered(&last, FetchedSource::MusicBrainz);
    assert_eq!(musicbrainz.name.as_deref(), Some("Test Person"));
    assert!(musicbrainz.bios.is_empty(), "MusicBrainz gives no bio");
    assert_eq!(musicbrainz.other_names, ["T. Person"]);
    assert!(musicbrainz.links.iter().any(|link| link.url == "https://example.test/home"));
    let discogs = answered(&last, FetchedSource::Discogs);
    assert_eq!(discogs.name.as_deref(), Some("Test Person"));
    assert_eq!(discogs.bios["en"], "Discogs says so.");
    assert_eq!(discogs.other_names, ["Testy"]);
    assert_eq!(discogs.pictures, ["https://img.example.test/one.jpg"]);
    let wikipedia = answered(&last, FetchedSource::Wikipedia);
    assert_eq!(wikipedia.bios.len(), 1, "only the languages asked, that the person has");
    assert_eq!(wikipedia.bios["en"], "Wikipedia says so.");
    assert_eq!(
        wikipedia.links,
        [SourceLink {
            language: Some("en".into()),
            url: "https://en.wikipedia.org/wiki/Test_Person".into()
        }]
    );
    let commons = answered(&last, FetchedSource::Commons);
    assert_eq!(
        commons.pictures,
        ["https://commons.wikimedia.org/wiki/Special:FilePath/Test_Picture.jpg"]
    );
}

/// A person with no linked record asks no source.
#[tokio::test]
async fn a_person_with_no_linked_record_asks_no_source() {
    let providers = FakeCatalogs::over(Http::for_test()).providers();
    let none = request(false, false);

    assert!(SourcesSnapshot::asking(&none).sources.is_empty());
    assert!(ask(&providers, None, none).await.sources.is_empty());
}

/// A catalog without the record has nothing to give, which is not an
/// unreachable source; Wikipedia and Commons have nothing either, as no
/// catalog names a Wikidata item.
#[tokio::test]
async fn a_catalog_without_the_record_has_nothing_to_give() {
    let origin = routed_server(vec![]).await;
    let providers = FakeCatalogs::over(http_over(&origin)).providers();
    let last = ask(&providers, None, request(true, false)).await;
    assert_eq!(last.sources.len(), 3);

    for (_, state) in &last.sources {
        assert_eq!(*state, SourceState::Answered(SourceValues::default()));
    }
}

/// A linked Discogs record without a stored key is a source that needs the
/// key, and the other sources still answer.
#[tokio::test]
async fn discogs_without_a_key_needs_the_key() {
    let origin = routed_server(vec![("/ws/2/artist/mb-1", 200, MB_ARTIST.to_string())]).await;
    let providers = FakeCatalogs::over(http_over(&origin)).providers();
    let last = ask(&providers, None, request(true, true)).await;
    assert_eq!(last.sources.len(), 4);

    assert!(last.sources.contains(&(FetchedSource::Discogs, SourceState::NeedsKey)));
    assert_eq!(answered(&last, FetchedSource::MusicBrainz).name.as_deref(), Some("Test Person"));
}

/// A linked Discogs record without a stored key leaves no Wikipedia page
/// to find when MusicBrainz names none, so Wikipedia has nothing to give
/// rather than being out of reach.
#[tokio::test]
async fn discogs_without_a_key_leaves_wikipedia_with_nothing() {
    const MB_WITHOUT_WIKIDATA: &str = r#"{ "id": "mb-1", "name": "Test Person" }"#;
    let origin =
        routed_server(vec![("/ws/2/artist/mb-1", 200, MB_WITHOUT_WIKIDATA.to_string())]).await;
    let providers = FakeCatalogs::over(http_over(&origin)).providers();
    let last = ask(&providers, None, request(true, true)).await;

    assert!(last.sources.contains(&(FetchedSource::Discogs, SourceState::NeedsKey)));
    assert_eq!(answered(&last, FetchedSource::Wikipedia), SourceValues::default());
    assert_eq!(answered(&last, FetchedSource::Commons), SourceValues::default());
}

/// A catalog that refuses the request is unreachable for good, and it names
/// no page, so Wikipedia and Commons have nothing to give.
#[tokio::test]
async fn a_refusing_catalog_is_unreachable_for_good() {
    let origin = routed_server(vec![("/ws/2/artist/mb-1", 400, String::new())]).await;
    let providers = FakeCatalogs::over(http_over(&origin)).providers();
    let last = ask(&providers, None, request(true, false)).await;

    assert!(last
        .sources
        .contains(&(FetchedSource::MusicBrainz, SourceState::Unreachable(SourceFailure::Lasting))));
    assert_eq!(answered(&last, FetchedSource::Wikipedia), SourceValues::default());
    assert_eq!(answered(&last, FetchedSource::Commons), SourceValues::default());
}

/// A Wikidata item in a list of links is found whatever the page's form.
#[test]
fn a_wikidata_item_is_found_in_the_links() {
    assert_eq!(
        wikidata_item(["https://example.test/x", "https://www.wikidata.org/wiki/Q42"]),
        Some("Q42".to_string())
    );
    assert_eq!(wikidata_item(["https://www.wikidata.org/wiki/Property:P18"]), None);
    assert_eq!(wikidata_item(["not a url"]), None);
}
