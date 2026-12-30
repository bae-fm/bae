use super::*;
use crate::discogs::client::tests::{scripted_server, served_by};
use std::sync::atomic::Ordering;

const ARTIST_DOCUMENT: &str = r#"{
  "id": 4242,
  "name": "Test Artist (3)",
  "profile": "A [a=Other Act] spin-off.\r\n[b]Formed[/b] for tests. See [url=https://example.test/x]the site[/url].",
  "urls": ["https://example.test/band", " ", "https://example.test/fans"],
  "namevariations": ["The Test Artist", "T. Artist"],
  "images": [
    { "type": "secondary", "uri": "https://img.example.test/two.jpg", "uri150": "https://img.example.test/two-150.jpg" },
    { "type": "primary", "uri": "https://img.example.test/one.jpg", "uri150": "https://img.example.test/one-150.jpg" }
  ],
  "members": [
    { "id": 11, "name": "First Member (2)", "active": true, "resource_url": "https://api.discogs.com/artists/11" },
    { "id": 12, "name": " ", "active": false },
    { "id": 0, "name": "Unlisted Member", "active": true }
  ],
  "groups": [
    { "id": 0, "name": "Unlisted Band", "active": true },
    { "id": 21, "name": "Bigger Band", "active": true }
  ]
}"#;

/// An artist's document gives its profile as the text Discogs shows, its
/// links, the other names it goes by and its pictures, the primary one first.
#[tokio::test]
async fn an_artist_lookup_reads_the_profile_links_names_and_pictures() {
    let (url, requests) = scripted_server(vec![(200, ARTIST_DOCUMENT.to_string())]).await;
    let client = DiscogsClient::new(served_by(&url), "token".into());

    let artist = client.get_artist("4242", CallClass::REQUESTED).await.unwrap();

    assert_eq!(artist.id, "4242");
    assert_eq!(artist.name, "Test Artist");
    assert_eq!(
        artist.profile.as_deref(),
        Some("A Other Act spin-off.\r\nFormed for tests. See the site.")
    );
    assert_eq!(artist.links, ["https://example.test/band", "https://example.test/fans"]);
    assert_eq!(artist.name_variations, ["The Test Artist", "T. Artist"]);
    assert_eq!(
        artist.pictures,
        ["https://img.example.test/one.jpg", "https://img.example.test/two.jpg"]
    );
    assert_eq!(requests.load(Ordering::SeqCst), 1);
}

/// An artist's document gives the members it has and the bands it is in, each
/// by its Discogs id and its name without Discogs' number, with no
/// instrument, and leaves out an artist with no name or with id 0, which
/// Discogs answers for one with no page.
#[tokio::test]
async fn an_artist_lookup_reads_its_members_and_its_bands() {
    let (url, _requests) = scripted_server(vec![(200, ARTIST_DOCUMENT.to_string())]).await;
    let client = DiscogsClient::new(served_by(&url), "token".into());

    let artist = client.get_artist("4242", CallClass::REQUESTED).await.unwrap();

    let named = |id: &str, name: &str| CatalogMembership {
        catalog: LookupCatalog::Discogs,
        id: id.into(),
        name: name.into(),
        instruments: vec![],
    };
    assert_eq!(artist.members, [named("11", "First Member")]);
    assert_eq!(artist.bands, [named("21", "Bigger Band")]);
}

/// An artist Discogs lacks is not found.
#[tokio::test]
async fn an_artist_discogs_lacks_is_not_found() {
    let (url, _requests) = scripted_server(vec![(404, String::new())]).await;
    let client = DiscogsClient::new(served_by(&url), "token".into());

    let found = client.get_artist("1", CallClass::REQUESTED).await;

    assert!(matches!(found, Err(DiscogsError::NotFound)));
}

/// A search lists each artist with the name Discogs gives it, without the
/// number that tells two artists of one name apart, and its thumbnail.
#[tokio::test]
async fn an_artist_search_lists_each_match() {
    let body = r#"{
      "pagination": { "pages": 1, "page": 1 },
      "results": [
        { "id": 4242, "type": "artist", "title": "Test Artist (3)",
          "thumb": "https://img.example.test/t.jpg" },
        { "id": 7, "type": "artist", "title": "Test Artist", "thumb": "" }
      ]
    }"#;
    let (url, _requests) = scripted_server(vec![(200, body.to_string())]).await;
    let client = DiscogsClient::new(served_by(&url), "token".into());

    let found = client.search_artists("Test Artist", CallClass::REQUESTED).await.unwrap();

    assert_eq!(
        found,
        [
            DiscogsArtistMatch {
                id: "4242".into(),
                name: "Test Artist".into(),
                thumbnail: Some("https://img.example.test/t.jpg".into())
            },
            DiscogsArtistMatch { id: "7".into(), name: "Test Artist".into(), thumbnail: None },
        ]
    );
}

/// A blank name asks nothing.
#[tokio::test]
async fn a_blank_name_searches_nothing() {
    let (url, requests) = scripted_server(vec![]).await;
    let client = DiscogsClient::new(served_by(&url), "token".into());

    assert!(client.search_artists(" ", CallClass::REQUESTED).await.unwrap().is_empty());
    assert_eq!(requests.load(Ordering::SeqCst), 0);
}
