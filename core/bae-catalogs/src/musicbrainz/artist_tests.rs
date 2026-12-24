use super::*;
use crate::musicbrainz::tests::served_by;
use crate::test_fixtures::{recording_server, response_server};
use std::sync::atomic::Ordering;

const ARTIST_DOCUMENT: &str = r#"{
  "id": "artist-1",
  "name": "Test Artist",
  "sort-name": "Artist, Test",
  "disambiguation": "the test group",
  "type": "Group",
  "country": "XX",
  "life-span": { "begin": "1990", "end": null, "ended": false },
  "annotation": "A group made up for tests.",
  "aliases": [
    { "name": "Test Alias", "sort-name": "Alias, Test", "locale": null, "type": null },
    { "name": "Tester", "sort-name": "Tester", "locale": "en", "type": "Artist name" },
    { "name": "Test Hint", "sort-name": "Hint, Test", "locale": null, "type": "Search hint" }
  ],
  "relations": [
    { "type": "official homepage", "target-type": "url",
      "url": { "resource": "https://example.test/band" } },
    { "type": "wikidata", "target-type": "url",
      "url": { "resource": "https://www.wikidata.org/wiki/Q42" } },
    { "type": "member of band", "target-type": "artist", "direction": "forward",
      "attributes": ["original"],
      "artist": { "id": "other", "name": "Other" } },
    { "type": "member of band", "target-type": "artist", "direction": "backward",
      "attributes": ["original", "additional", "bass guitar", "lead vocals"],
      "attribute-credits": { "bass guitar": "bass" },
      "artist": { "id": "member-1", "name": "First Member" } },
    { "type": "member of band", "target-type": "artist", "direction": "backward",
      "artist": { "name": "Member Without Id" } },
    { "type": "is person", "target-type": "artist", "direction": "backward",
      "artist": { "id": "alias-1", "name": "Other Name" } }
  ]
}"#;

/// An artist's document gives its name, annotation, other names, the
/// addresses it links and what MusicBrainz says of it in its short fields. An
/// alias of the type *Search hint* lists a misspelling, so it is no name.
#[tokio::test]
async fn an_artist_lookup_reads_the_name_annotation_aliases_and_links() {
    let (url, requests, paths) = recording_server(vec![(200, ARTIST_DOCUMENT.to_string())]).await;
    let musicbrainz = served_by(&url);

    let artist = musicbrainz.lookup_artist("artist-1", CallClass::REQUESTED).await.unwrap();

    assert_eq!(artist.name, "Test Artist");
    assert_eq!(artist.annotation.as_deref(), Some("A group made up for tests."));
    assert_eq!(artist.aliases, ["Test Alias", "Tester"]);
    assert_eq!(artist.links, ["https://example.test/band", "https://www.wikidata.org/wiki/Q42"]);
    assert_eq!(
        artist.says,
        MbArtistSays {
            disambiguation: Some("the test group".into()),
            kind: Some(MbArtistKind::Group),
            country: Some("XX".into()),
            begin: Some("1990".into()),
            end: None,
        }
    );
    assert_eq!(requests.load(Ordering::SeqCst), 1);
    let path = paths.lock().unwrap()[0].clone();
    assert!(
        path.contains("/ws/2/artist/artist-1?inc=url-rels+artist-rels+aliases+annotation&fmt=json"),
        "{path}"
    );
}

/// An artist's document gives the members it has and the bands it is in,
/// each by its MusicBrainz id, with the instruments the membership names in
/// the words its credit prints, and leaves out every other relation to an
/// artist, a membership whose artist has no id, and the attributes that name
/// no instrument.
#[tokio::test]
async fn an_artist_lookup_reads_its_members_and_its_bands() {
    let (url, _requests, _paths) = recording_server(vec![(200, ARTIST_DOCUMENT.to_string())]).await;
    let musicbrainz = served_by(&url);

    let artist = musicbrainz.lookup_artist("artist-1", CallClass::REQUESTED).await.unwrap();

    assert_eq!(
        artist.members,
        [CatalogMembership {
            catalog: LookupCatalog::MusicBrainz,
            id: "member-1".into(),
            name: "First Member".into(),
            instruments: vec!["bass".into(), "lead vocals".into()],
        }]
    );
    assert_eq!(
        artist.bands,
        [CatalogMembership {
            catalog: LookupCatalog::MusicBrainz,
            id: "other".into(),
            name: "Other".into(),
            instruments: vec![],
        }]
    );
}

/// An artist MusicBrainz lacks is not found, and the answer is kept.
#[tokio::test]
async fn an_artist_musicbrainz_lacks_is_not_found() {
    let (url, _requests) = response_server(vec![(404, String::new())]).await;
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
    let (url, _requests, paths) = recording_server(vec![(200, body.to_string())]).await;
    let musicbrainz = served_by(&url);

    let found = musicbrainz.search_artists("Test Artist", CallClass::REQUESTED).await.unwrap();

    assert_eq!(
        found,
        [
            MbArtistMatch {
                id: "a-1".into(),
                name: "Test Artist".into(),
                says: MbArtistSays {
                    disambiguation: Some("the test group".into()),
                    kind: Some(MbArtistKind::Group),
                    country: Some("XX".into()),
                    begin: Some("1990-05".into()),
                    end: Some("2001".into()),
                },
            },
            MbArtistMatch {
                id: "a-2".into(),
                name: "Test Artist".into(),
                says: MbArtistSays::default(),
            },
        ]
    );
    let path = paths.lock().unwrap()[0].clone();
    assert!(path.contains("/ws/2/artist?query=artist%3A%22Test+Artist%22"), "{path}");
}

/// A blank name asks nothing.
#[tokio::test]
async fn a_blank_name_searches_nothing() {
    let (url, requests) = response_server(vec![]).await;
    let musicbrainz = served_by(&url);

    let found = musicbrainz.search_artists("  ", CallClass::REQUESTED).await.unwrap();

    assert!(found.is_empty());
    assert_eq!(requests.load(Ordering::SeqCst), 0);
}

/// MusicBrainz's error in place of an artist search's results is its failure,
/// not an empty list, and searching again asks MusicBrainz again.
#[tokio::test]
async fn an_artist_search_answered_with_an_error_fails_and_is_asked_again() {
    let (url, requests) = response_server(vec![
        (200, r#"{"error":"Search is down"}"#.into()),
        (200, r#"{"artists":[]}"#.into()),
    ])
    .await;
    let musicbrainz = served_by(&url);
    let error = musicbrainz
        .search_artists("Test Artist", CallClass::REQUESTED)
        .await
        .expect_err("the first answer is an error");
    assert!(matches!(error, MusicBrainzError::ErrorAnswer(_)), "{error}");
    let found = musicbrainz
        .search_artists("Test Artist", CallClass::REQUESTED)
        .await
        .expect("the second answer is the search's results");
    assert!(found.is_empty());
    assert_eq!(requests.load(Ordering::SeqCst), 2);
}
