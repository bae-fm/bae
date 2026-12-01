use super::*;
use crate::musicbrainz::tests::mb_recording_server;
use std::sync::atomic::Ordering;

fn served_by(origin: &str) -> Wikidata {
    Wikidata::for_test(
        Http::for_test().serve("en.wikipedia.org", origin).serve("de.wikipedia.org", origin),
    )
}

const SUMMARY: &str = r#"{
  "type": "standard",
  "title": "Test Person",
  "extract": "Test Person is a person made up for tests.",
  "content_urls": { "desktop": { "page": "https://en.wikipedia.org/wiki/Test_Person" } }
}"#;

/// A page's summary gives its extract and the address of the page, asked of
/// the Wikipedia of the language, with the title's spaces as underscores and
/// its other characters escaped.
#[tokio::test]
async fn a_summary_gives_the_extract_and_the_page_address() {
    let (url, requests, paths) = mb_recording_server(vec![(200, SUMMARY.to_string())]).await;
    let wikipedia = served_by(&url);

    let summary = wikipedia
        .fetch_wikipedia_summary("en", "Test Person/Band?", CallClass::REQUESTED)
        .await
        .unwrap()
        .expect("the page has a summary");

    assert_eq!(summary.extract, "Test Person is a person made up for tests.");
    assert_eq!(summary.url, "https://en.wikipedia.org/wiki/Test_Person");
    assert_eq!(requests.load(Ordering::SeqCst), 1);
    let path = paths.lock().unwrap()[0].clone();
    assert!(path.contains("/api/rest_v1/page/summary/Test_Person%2FBand%3F"), "{path}");
}

/// A page that does not exist has no summary, and a page with an empty
/// extract has none either.
#[tokio::test]
async fn a_missing_page_and_an_empty_extract_give_no_summary() {
    let empty = r#"{"title":"T","extract":"  ","content_urls":{"desktop":{"page":"https://en.wikipedia.org/wiki/T"}}}"#;
    let (url, _requests, _paths) =
        mb_recording_server(vec![(404, String::new()), (200, empty.to_string())]).await;
    let wikipedia = served_by(&url);

    let missing =
        wikipedia.fetch_wikipedia_summary("de", "Nothing", CallClass::REQUESTED).await.unwrap();
    let blank = wikipedia.fetch_wikipedia_summary("de", "T", CallClass::REQUESTED).await.unwrap();

    assert_eq!(missing, None);
    assert_eq!(blank, None);
}
