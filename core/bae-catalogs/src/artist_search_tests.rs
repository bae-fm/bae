use super::*;
use crate::discogs::client::Discogs;
use crate::fake_catalogs::FakeCatalogs;
use crate::musicbrainz::MbArtistKind;
use crate::providers::CatalogSession;
use crate::test_fixtures::routed_server;
use bae_util::http::Http;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_host::FakeHost;
use std::sync::Arc;
use tokio::sync::watch;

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
    let musicbrainz = MusicBrainz::for_test(http_over(&origin));

    let found = search_catalog_artists(
        &musicbrainz,
        None,
        LookupCatalog::MusicBrainz,
        "Test Artist",
        CallClass::REQUESTED,
    )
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

/// A Discogs search lists each artist with its name and no picture, though its
/// answer names one, asked with the stored key's client, and is refused
/// without one.
#[tokio::test]
async fn discogs_lists_names_and_needs_a_key() {
    let origin = routed_server(vec![("/database/search", 200, DISCOGS_SEARCH.to_string())]).await;
    let http = http_over(&origin);
    let musicbrainz = MusicBrainz::for_test(http.clone());
    let client = DiscogsClient::new(Arc::new(Discogs::for_test(http)), "token".into());

    let found = search_catalog_artists(
        &musicbrainz,
        Some(&client),
        LookupCatalog::Discogs,
        "Test Artist",
        CallClass::REQUESTED,
    )
    .await
    .unwrap();
    let refused = search_catalog_artists(
        &musicbrainz,
        None,
        LookupCatalog::Discogs,
        "Test Artist",
        CallClass::REQUESTED,
    )
    .await;

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "Test Artist");
    assert_eq!(found[0].says, CatalogSays::Discogs);
    assert!(matches!(refused, Err(CatalogError::DiscogsNotConfigured)));
}

/// A finished search is its artists, the missing key, or a catalog out of
/// reach, never an error for the screen to catch.
#[tokio::test]
async fn a_finished_search_is_a_state_a_screen_shows() {
    let origin = routed_server(vec![("/ws/2/artist", 200, MB_SEARCH.to_string())]).await;
    let musicbrainz = MusicBrainz::for_test(http_over(&origin));
    let found = search_catalog_artists(
        &musicbrainz,
        None,
        LookupCatalog::MusicBrainz,
        "Test Artist",
        CallClass::REQUESTED,
    );
    let CatalogSearchState::Found { matches, selected_record_id, discogs_page } =
        CatalogSearchState::of(LookupCatalog::MusicBrainz, "Test Artist", found.await)
    else {
        panic!("a search that answers lists what it found");
    };
    assert_eq!(matches.len(), 2);
    // A picker selects the best match, which the search lists first.
    assert_eq!(selected_record_id.as_deref(), Some(matches[0].record_id.as_str()));
    assert_eq!(discogs_page, None);
    let discogs = |search| CatalogSearchState::of(LookupCatalog::Discogs, "Test Artist", search);
    assert_eq!(
        discogs(Ok(Vec::new())),
        CatalogSearchState::Found {
            matches: Vec::new(),
            selected_record_id: None,
            discogs_page: None
        }
    );

    let needs_key = search_catalog_artists(
        &musicbrainz,
        None,
        LookupCatalog::Discogs,
        "Test Artist",
        CallClass::REQUESTED,
    )
    .await;
    assert_eq!(discogs(needs_key), CatalogSearchState::NeedsKey);

    let down = routed_server(vec![("/ws/2/artist", 500, String::new())]).await;
    let musicbrainz = MusicBrainz::for_test(http_over(&down));
    let failed = search_catalog_artists(
        &musicbrainz,
        None,
        LookupCatalog::MusicBrainz,
        "Test Artist",
        CallClass::REQUESTED,
    )
    .await;
    assert_eq!(
        CatalogSearchState::of(LookupCatalog::MusicBrainz, "Test Artist", failed),
        CatalogSearchState::Unreachable
    );
}

fn matches(prefix: &str, count: usize) -> Vec<CatalogArtistMatch> {
    (0..count)
        .map(|i| CatalogArtistMatch {
            record_id: format!("{prefix}-{i}"),
            name: "Test Artist".into(),
            says: CatalogSays::Discogs,
        })
        .collect()
}

/// The picker's answer is each catalog's first few people, MusicBrainz's
/// first whatever order the answers came in, and names a catalog that failed.
#[test]
fn the_pickers_answer_takes_each_catalogs_best_and_names_the_failed() {
    let answered = CatalogPeopleState::of(
        "Test Artist",
        [
            (LookupCatalog::Discogs, Ok(matches("d", 2))),
            (LookupCatalog::MusicBrainz, Ok(matches("m", PICKER_MATCHES_PER_CATALOG + 3))),
        ],
    );
    let CatalogPeopleState::Answered { people, unreachable, .. } = &answered else {
        panic!("a finished search answers");
    };
    let records: Vec<_> = people.iter().map(|person| person.found.record_id.as_str()).collect();
    assert_eq!(records, ["m-0", "m-1", "m-2", "m-3", "m-4", "d-0", "d-1"]);
    assert!(unreachable.is_empty());

    let failed = CatalogPeopleState::of(
        "Test Artist",
        [
            (
                LookupCatalog::MusicBrainz,
                Err(CatalogError::MusicBrainz(crate::musicbrainz::MusicBrainzError::Timeout)),
            ),
            (LookupCatalog::Discogs, Ok(matches("d", 1))),
        ],
    );
    assert_eq!(
        failed,
        CatalogPeopleState::Answered {
            people: vec![CatalogPerson {
                catalog: LookupCatalog::Discogs,
                found: matches("d", 1).remove(0)
            }],
            unreachable: vec![LookupCatalog::MusicBrainz],
            discogs_page: LookupCatalog::Discogs.discogs_search_page("Test Artist"),
        }
    );
}

#[test]
fn the_discogs_search_page_encodes_the_typed_name() {
    let page = LookupCatalog::Discogs.discogs_search_page("Zo\u{eb} & Sons").map(String::from);

    assert_eq!(
        page.as_deref(),
        Some("https://www.discogs.com/search/?q=Zo%C3%AB+%26+Sons&type=artist")
    );
    assert_eq!(LookupCatalog::MusicBrainz.discogs_search_page("Zoe"), None);
}

#[test]
fn the_pickers_answer_names_the_discogs_search_while_it_lists_a_discogs_person() {
    let page = |state: &CatalogPeopleState| match state {
        CatalogPeopleState::Answered { discogs_page, .. } => discogs_page.clone().map(String::from),
        CatalogPeopleState::Searching { .. } => panic!("a finished search answers"),
    };
    let searched = "https://www.discogs.com/search/?q=Test+Artist&type=artist";
    let found = CatalogPeopleState::of(
        "Test Artist",
        [
            (LookupCatalog::MusicBrainz, Ok(matches("m", 1))),
            (LookupCatalog::Discogs, Ok(matches("d", 1))),
        ],
    );
    let none_from_discogs =
        CatalogPeopleState::of("Test Artist", [(LookupCatalog::MusicBrainz, Ok(matches("m", 1)))]);

    assert_eq!(page(&found).as_deref(), Some(searched));
    assert_eq!(page(&none_from_discogs), None);
    // The people the library doesn't hold decide whether the notice shows.
    let listed =
        |person: &CatalogPerson| found.showing(ShownCatalogPeople::new(vec![person.clone()]));
    let [musicbrainz, discogs] = found.people() else {
        panic!("each catalog found one person");
    };
    assert_eq!(page(&listed(musicbrainz)), None);
    assert_eq!(page(&listed(discogs)).as_deref(), Some(searched));
}

/// Picking a catalog's person credits a new person by the catalog's name for
/// them, linked to their record in that catalog alone.
#[test]
fn a_catalog_persons_credit_links_their_record() {
    let person = |catalog| CatalogPerson { catalog, found: matches("r", 1).remove(0) };

    let musicbrainz = person(LookupCatalog::MusicBrainz).credit();
    let discogs = person(LookupCatalog::Discogs).credit();

    assert_eq!(musicbrainz.name, "Test Artist");
    assert_eq!(
        (musicbrainz.musicbrainz_artist_id.as_deref(), musicbrainz.discogs_artist_id),
        (Some("r-0"), None)
    );
    assert_eq!(
        (discogs.musicbrainz_artist_id, discogs.discogs_artist_id.as_deref()),
        (None, Some("r-0"))
    );
}

/// While MusicBrainz turns everyone away, the search says it is busy, and then
/// gives what MusicBrainz answers.
#[tokio::test]
async fn a_search_says_musicbrainz_is_busy_until_it_answers() {
    const SEARCH: &str = "/ws/2/artist";
    let host = FakeHost::start().await;
    host.reroute_with_headers(SEARCH, 503, "x-ratelimit-zone: global\r\nretry-after: 1\r\n");
    host.hold(SEARCH);
    let providers = FakeCatalogs::over(http_over(host.base_url())).providers();
    let searching = CatalogSearchState::Searching { musicbrainz_busy: false };
    let (states, mut watch) = watch::channel(searching);
    let session = CatalogSession::new(None, vec![LookupCatalog::MusicBrainz], providers);
    let asking = session.ask_artist_search(LookupCatalog::MusicBrainz, "Test Artist", &states);
    let answering = async {
        // The first refusal begins the row, and the second goes on with it.
        host.wait_for_request(SEARCH, 1).await;
        host.let_one_through();
        host.wait_for_request(SEARCH, 2).await;
        watch
            .wait_for(|state| *state == CatalogSearchState::Searching { musicbrainz_busy: true })
            .await
            .unwrap();
        host.reroute(SEARCH, 200, MB_SEARCH);
        host.release();
    };
    tokio::time::timeout(HANG_GUARD, async { tokio::join!(asking, answering) })
        .await
        .expect("the search finishes");
    let CatalogSearchState::Found { ref matches, .. } = *states.borrow() else {
        panic!("the search finishes with its artists: {:?}", *states.borrow());
    };
    assert_eq!(matches.len(), 2);
}

/// While MusicBrainz turns everyone away, the picker's search says it is busy,
/// and then gives what the catalogs answer.
#[tokio::test]
async fn a_people_search_says_musicbrainz_is_busy_until_it_answers() {
    const SEARCH: &str = "/ws/2/artist";
    let host = FakeHost::start().await;
    host.reroute_with_headers(SEARCH, 503, "x-ratelimit-zone: global\r\nretry-after: 1\r\n");
    host.hold(SEARCH);
    let providers = FakeCatalogs::over(http_over(host.base_url())).providers();
    let searching = CatalogPeopleState::Searching { musicbrainz_busy: false };
    let (states, mut watch) = watch::channel(searching);
    let session = CatalogSession::new(None, vec![LookupCatalog::MusicBrainz], providers);
    let asking = session.ask_people_search("Test Artist", &states);
    let answering = async {
        // The first refusal begins the row, and the second goes on with it.
        host.wait_for_request(SEARCH, 1).await;
        host.let_one_through();
        host.wait_for_request(SEARCH, 2).await;
        watch
            .wait_for(|state| *state == CatalogPeopleState::Searching { musicbrainz_busy: true })
            .await
            .unwrap();
        host.reroute(SEARCH, 200, MB_SEARCH);
        host.release();
    };
    tokio::time::timeout(HANG_GUARD, async { tokio::join!(asking, answering) })
        .await
        .expect("the search finishes");
    assert_eq!(states.borrow().people().len(), 2);
}
