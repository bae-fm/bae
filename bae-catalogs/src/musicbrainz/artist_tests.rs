use super::*;
use crate::musicbrainz::tests::{mb_recording_server, served_by};
use std::sync::atomic::Ordering;

const ARTIST_DOCUMENT: &str = r#"{
  "id": "artist-1",
  "name": "Test Artist",
  "sort-name": "Artist, Test",
  "disambiguation": "the test group",
  "annotation": "A group made up for tests.",
  "aliases": [
    { "name": "Test Alias", "sort-name": "Alias, Test", "locale": null, "type": null },
    { "name": "Tester", "sort-name": "Tester", "locale": "en", "type": "Artist name" }
  ],
  "relations": [
    { "type": "official homepage", "target-type": "url",
      "url": { "resource": "https://example.test/band" } },
    { "type": "wikidata", "target-type": "url",
      "url": { "resource": "https://www.wikidata.org/wiki/Q42" } },
    { "type": "member of band", "target-type": "artist",
      "artist": { "id": "other", "name": "Other" } }
  ]
}"#;

/// An artist's document gives its name, annotation, other names and the
/// addresses it links, and leaves out the relations to other artists.
#[tokio::test]
async fn an_artist_lookup_reads_the_name_annotation_aliases_and_links() {
    let (url, requests, paths) =
        mb_recording_server(vec![(200, ARTIST_DOCUMENT.to_string())]).await;
    let musicbrainz = served_by(&url);

    let artist = musicbrainz.lookup_artist("artist-1", CallClass::REQUESTED).await.unwrap();

    assert_eq!(artist.name, "Test Artist");
    assert_eq!(artist.annotation.as_deref(), Some("A group made up for tests."));
    assert_eq!(artist.aliases, ["Test Alias", "Tester"]);
    assert_eq!(
        artist.links,
        [
            MbArtistLink {
                kind: "official homepage".into(),
                url: "https://example.test/band".into()
            },
            MbArtistLink {
                kind: "wikidata".into(),
                url: "https://www.wikidata.org/wiki/Q42".into()
            },
        ]
    );
    assert_eq!(requests.load(Ordering::SeqCst), 1);
    let path = paths.lock().unwrap()[0].clone();
    assert!(
        path.contains("/ws/2/artist/artist-1?inc=url-rels+aliases+annotation&fmt=json"),
        "{path}"
    );
}

/// An artist MusicBrainz lacks is not found, and the answer is kept.
#[tokio::test]
async fn an_artist_musicbrainz_lacks_is_not_found() {
    let (url, _requests) =
        crate::musicbrainz::tests::mb_response_server(vec![(404, String::new())]).await;
    let musicbrainz = served_by(&url);

    let found = musicbrainz.lookup_artist("gone", CallClass::REQUESTED).await;

    assert!(matches!(found, Err(MusicBrainzError::NotFound(id)) if id == "gone"));
}

/// A search lists each match with what MusicBrainz says of it.
#[tokio::test]
async fn an_artist_search_lists_each_match_with_what_musicbrainz_says() {
    let body = r#"{
      "count": 2, "offset": 0,
      "artists": [
        { "id": "a-1", "name": "Test Artist", "disambiguation": "the test group",
          "type": "Group", "country": "XX",
          "life-span": { "begin": "1990-05", "end": "2001", "ended": true } },
        { "id": "a-2", "name": "Test Artist" }
      ]
    }"#;
    let (url, _requests, paths) = mb_recording_server(vec![(200, body.to_string())]).await;
    let musicbrainz = served_by(&url);

    let found = musicbrainz.search_artists("Test Artist", CallClass::REQUESTED).await.unwrap();

    assert_eq!(
        found,
        [
            MbArtistMatch {
                id: "a-1".into(),
                name: "Test Artist".into(),
                disambiguation: Some("the test group".into()),
                kind: Some("Group".into()),
                country: Some("XX".into()),
                begin: Some("1990-05".into()),
                end: Some("2001".into()),
            },
            MbArtistMatch {
                id: "a-2".into(),
                name: "Test Artist".into(),
                disambiguation: None,
                kind: None,
                country: None,
                begin: None,
                end: None,
            },
        ]
    );
    let path = paths.lock().unwrap()[0].clone();
    assert!(path.contains("/ws/2/artist?query=artist%3A%22Test+Artist%22"), "{path}");
}

/// A blank name asks nothing.
#[tokio::test]
async fn a_blank_name_searches_nothing() {
    let (url, requests) = crate::musicbrainz::tests::mb_response_server(vec![]).await;
    let musicbrainz = served_by(&url);

    let found = musicbrainz.search_artists("  ", CallClass::REQUESTED).await.unwrap();

    assert!(found.is_empty());
    assert_eq!(requests.load(Ordering::SeqCst), 0);
}
