use super::*;
use crate::discogs::client::Discogs;
use crate::fake_catalogs::FakeCatalogs;
use crate::musicbrainz::MbArtistKind;
use crate::test_fixtures::routed_server;
use bae_util::http::Http;
use std::sync::Arc;

fn http_over(origin: &str) -> Http {
    Http::for_test().serve("musicbrainz.org", origin).serve("api.discogs.com", origin)
}

const MB_SEARCH: &str = r#"{"artists":[
  {"id":"a-1","name":"Test Artist","disambiguation":"the group","type":"Group","country":"XX",
   "life-span":{"begin":"1990","end":"2001"}},
  {"id":"a-2","name":"Test Artist"}]}"#;

const DISCOGS_SEARCH: &str = r#"{"results":[
  {"id":4242,"type":"artist","title":"Test Artist (3)","thumb":"https://img.example.test/t.jpg"}]}"#;

/// A MusicBrainz search lists each artist with the type, country, life span
/// and disambiguation MusicBrainz gives it, and needs no key.
#[tokio::test]
async fn musicbrainz_lists_what_it_says_of_each_artist() {
    let origin = routed_server(vec![("/ws/2/artist", 200, MB_SEARCH.to_string())]).await;
    let providers = FakeCatalogs::over(http_over(&origin)).providers();

    let found = search_catalog_artists(&providers, None, LookupCatalog::MusicBrainz, "Test Artist")
        .await
        .unwrap();

    assert_eq!(found.len(), 2);
    assert_eq!(found[0].record_id, "a-1");
    assert_eq!(
        found[0].says,
        CatalogSays::MusicBrainz(MbArtistSays {
            disambiguation: Some("the group".into()),
            kind: Some(MbArtistKind::Group),
            country: Some("XX".into()),
            begin: Some("1990".into()),
            end: Some("2001".into()),
        })
    );
    assert_eq!(found[1].says, CatalogSays::MusicBrainz(MbArtistSays::default()));
}

/// A Discogs search lists each artist with its name and thumbnail, asked
/// with the stored key's client, and is refused without one.
#[tokio::test]
async fn discogs_lists_name_and_thumbnail_and_needs_a_key() {
    let origin = routed_server(vec![("/database/search", 200, DISCOGS_SEARCH.to_string())]).await;
    let http = http_over(&origin);
    let providers = FakeCatalogs::over(http.clone()).providers();
    let client = DiscogsClient::new(Arc::new(Discogs::for_test(http)), "token".into());

    let found =
        search_catalog_artists(&providers, Some(&client), LookupCatalog::Discogs, "Test Artist")
            .await
            .unwrap();
    let refused =
        search_catalog_artists(&providers, None, LookupCatalog::Discogs, "Test Artist").await;

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "Test Artist");
    assert_eq!(
        found[0].says,
        CatalogSays::Discogs { thumbnail: Some("https://img.example.test/t.jpg".into()) }
    );
    assert!(matches!(refused, Err(CatalogError::DiscogsNotConfigured)));
}

/// A finished search is its artists, the missing key, or a catalog out of
/// reach, never an error for the screen to catch.
#[tokio::test]
async fn a_finished_search_is_a_state_a_screen_shows() {
    let origin = routed_server(vec![("/ws/2/artist", 200, MB_SEARCH.to_string())]).await;
    let providers = FakeCatalogs::over(http_over(&origin)).providers();
    let found = search_catalog_artists(&providers, None, LookupCatalog::MusicBrainz, "Test Artist");
    assert!(matches!(
        CatalogSearchState::of(found.await),
        CatalogSearchState::Found(artists) if artists.len() == 2
    ));

    let needs_key =
        search_catalog_artists(&providers, None, LookupCatalog::Discogs, "Test Artist").await;
    assert_eq!(CatalogSearchState::of(needs_key), CatalogSearchState::NeedsKey);

    let down = routed_server(vec![("/ws/2/artist", 500, String::new())]).await;
    let providers = FakeCatalogs::over(http_over(&down)).providers();
    let failed =
        search_catalog_artists(&providers, None, LookupCatalog::MusicBrainz, "Test Artist").await;
    assert_eq!(CatalogSearchState::of(failed), CatalogSearchState::Unreachable);
}

fn matches(prefix: &str, count: usize) -> Vec<CatalogArtistMatch> {
    (0..count)
        .map(|i| CatalogArtistMatch {
            record_id: format!("{prefix}-{i}"),
            name: "Test Artist".into(),
            says: CatalogSays::Discogs { thumbnail: None },
        })
        .collect()
}

/// The picker's answer is each catalog's first few people, MusicBrainz's
/// first whatever order the answers came in, and names a catalog that failed;
/// Discogs refused for want of a key is left out without a word.
#[test]
fn the_pickers_answer_takes_each_catalogs_best_and_names_the_failed() {
    let answered = CatalogPeopleState::of([
        (LookupCatalog::Discogs, Ok(matches("d", 2))),
        (LookupCatalog::MusicBrainz, Ok(matches("m", PICKER_MATCHES_PER_CATALOG + 3))),
    ]);
    let CatalogPeopleState::Answered { people, unreachable } = &answered else {
        panic!("a finished search answers");
    };
    let records: Vec<_> = people.iter().map(|person| person.found.record_id.as_str()).collect();
    assert_eq!(records, ["m-0", "m-1", "m-2", "m-3", "m-4", "d-0", "d-1"]);
    assert!(unreachable.is_empty());

    let no_key = CatalogPeopleState::of([
        (
            LookupCatalog::MusicBrainz,
            Err(CatalogError::MusicBrainz(crate::musicbrainz::MusicBrainzError::Timeout)),
        ),
        (LookupCatalog::Discogs, Err(CatalogError::DiscogsNotConfigured)),
    ]);
    assert_eq!(
        no_key,
        CatalogPeopleState::Answered {
            people: Vec::new(),
            unreachable: vec![LookupCatalog::MusicBrainz]
        }
    );
}

/// A person whose record the library holds leaves the answer, and the
/// records the answer asks about are those of the people it found.
#[test]
fn the_pickers_answer_leaves_out_held_records() {
    let answered = CatalogPeopleState::of([
        (LookupCatalog::MusicBrainz, Ok(matches("m", 2))),
        (LookupCatalog::Discogs, Ok(matches("d", 1))),
    ]);
    assert_eq!(answered.records(LookupCatalog::MusicBrainz), ["m-0", "m-1"]);
    assert_eq!(CatalogPeopleState::Searching.records(LookupCatalog::Discogs), Vec::<String>::new());

    let kept = answered
        .without_held(|catalog, record| catalog == LookupCatalog::MusicBrainz && record == "m-1");
    assert_eq!(kept.records(LookupCatalog::MusicBrainz), ["m-0"]);
    assert_eq!(kept.records(LookupCatalog::Discogs), ["d-0"]);
}
