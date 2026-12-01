use super::*;
use crate::discogs::client::Discogs;
use crate::fake_catalogs::FakeCatalogs;
use bae_util::http::Http;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// A server answering each request with the response of the first route whose
/// text its path contains, and 404 for a path no route names.
async fn routed_server(routes: Vec<(&'static str, u16, String)>) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    bae_util::test_spawn::task(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                return;
            };
            let mut buffer = [0; 4096];
            let count = stream.read(&mut buffer).await.unwrap();
            let request = std::str::from_utf8(&buffer[..count]).unwrap();
            let path = request.split_whitespace().nth(1).unwrap_or_default();
            let (status, body) = routes
                .iter()
                .find(|(part, _, _)| path.contains(part))
                .map_or((404, String::new()), |(_, status, body)| (*status, body.clone()));
            let response = format!(
                "HTTP/1.1 {status} Response\r\nContent-Type: application/json\r\n\
                 Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).await.unwrap();
        }
    });
    origin
}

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

fn request(musicbrainz: bool, discogs: bool) -> PersonSourcesRequest {
    PersonSourcesRequest {
        musicbrainz: musicbrainz.then(|| "mb-1".to_string()),
        discogs: discogs.then(|| "7".to_string()),
        languages: vec!["en".to_string(), "fr".to_string()],
    }
}

async fn read_to_end(read: &PersonSourcesRead, sources: usize) -> SourcesSnapshot {
    let mut last = read.next().await;
    while last.sources.iter().any(|(_, state)| *state == SourceState::Asking) {
        last = tokio::time::timeout(std::time::Duration::from_secs(20), read.next())
            .await
            .expect("the sources finish");
    }
    assert_eq!(last.sources.len(), sources);
    last
}

fn answered(snapshot: &SourcesSnapshot, source: FetchedSource) -> SourceValues {
    match snapshot.sources.iter().find(|(known, _)| *known == source).unwrap() {
        (_, SourceState::Answered(values)) => values.clone(),
        (_, state) => panic!("{source:?} did not answer: {state:?}"),
    }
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
    let read = PersonSourcesRead::start(providers, Some(discogs), request(true, true));

    let first = read.next().await;
    assert_eq!(
        first.sources.iter().map(|(source, state)| (*source, state.clone())).collect::<Vec<_>>(),
        [
            (FetchedSource::MusicBrainz, SourceState::Asking),
            (FetchedSource::Discogs, SourceState::Asking),
            (FetchedSource::Wikipedia, SourceState::Asking),
            (FetchedSource::Commons, SourceState::Asking),
        ]
    );
    let last = read_to_end(&read, 4).await;

    let musicbrainz = answered(&last, FetchedSource::MusicBrainz);
    assert_eq!(musicbrainz.name.as_deref(), Some("Test Person"));
    assert_eq!(musicbrainz.bios["en"], "MusicBrainz says so.");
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
    let read = PersonSourcesRead::start(providers, None, request(false, false));

    assert!(read.next().await.sources.is_empty());
}

/// A catalog without the record has nothing to give, which is not an
/// unreachable source; Wikipedia and Commons have nothing either, as no
/// catalog names a Wikidata item.
#[tokio::test]
async fn a_catalog_without_the_record_has_nothing_to_give() {
    let origin = routed_server(vec![]).await;
    let providers = FakeCatalogs::over(http_over(&origin)).providers();
    let read = PersonSourcesRead::start(providers, None, request(true, false));

    let last = read_to_end(&read, 3).await;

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
    let read = PersonSourcesRead::start(providers, None, request(true, true));

    let last = read_to_end(&read, 4).await;

    assert!(last.sources.contains(&(FetchedSource::Discogs, SourceState::NeedsKey)));
    assert_eq!(answered(&last, FetchedSource::MusicBrainz).name.as_deref(), Some("Test Person"));
}

/// A source that fails other than by lacking the record is unreachable, and
/// a Wikipedia that cannot be told of is unreachable too, as the question of
/// its page stays open.
#[tokio::test]
async fn a_failing_catalog_is_unreachable() {
    let origin = routed_server(vec![("/ws/2/artist/mb-1", 400, String::new())]).await;
    let providers = FakeCatalogs::over(http_over(&origin)).providers();
    let read = PersonSourcesRead::start(providers, None, request(true, false));

    let last = read_to_end(&read, 3).await;

    for (_, state) in &last.sources {
        assert_eq!(*state, SourceState::Unreachable);
    }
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
