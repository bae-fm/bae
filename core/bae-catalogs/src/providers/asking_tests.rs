//! Which server a request goes to, and that no other one is asked.

use crate::artist_lists::{ArtistList, ListNext, RoleTargetKind};
use crate::artist_search::{CatalogPeopleState, CatalogSearchState};
use crate::catalog::{Catalog, LookupCatalog};
use crate::discogs::client::Discogs;
use crate::listed_albums::ListedAlbumKey;
use crate::musicbrainz::{DiscogsPage, MusicBrainz};
use crate::person_sources::{
    FetchedSource, PersonSourcesRequest, SourceState, SourceValues, SourcesSnapshot,
};
use crate::providers::{CatalogSession, Providers};
use crate::rate_limiter::CallClass;
use crate::search::{search_provider, SearchQuery};
use crate::servers::{AskedServers, CatalogServer};
use crate::test_releases::{discogs_search_json, mb_barcode_search_json};
use crate::wikidata::Wikidata;
use crate::CatalogError;
use bae_util::http::Http;
use bae_util::test_host::FakeHost;
use std::collections::BTreeMap;
use std::sync::Arc;

const BARCODE: &str = "0000000000017";
const MIRROR: &str = "https://mirror.test";

/// The mirror and the official services, each a host of its own.
struct Hosts {
    mirror: FakeHost,
    official: FakeHost,
    providers: Providers,
}

async fn hosts() -> Hosts {
    hosts_over(Http::for_test()).await
}

async fn hosts_over(http: Http) -> Hosts {
    let mirror = FakeHost::start().await;
    let official = FakeHost::start().await;
    let http = http
        .serve("musicbrainz.org", official.base_url())
        .serve("api.discogs.com", official.base_url())
        .serve("mirror.test", mirror.base_url());
    let providers = providers_over(http);
    Hosts { mirror, official, providers }
}

fn providers_over(http: Http) -> Providers {
    Providers::for_test(
        http.clone(),
        Arc::new(MusicBrainz::for_test(http.clone())),
        Arc::new(Discogs::for_test(http.clone())),
        Arc::new(Wikidata::for_test(http.clone())),
    )
    .with_test_mirrors(
        Arc::new(MusicBrainz::mirror_for_test(http.clone(), MIRROR)),
        Arc::new(Discogs::mirror_for_test(http, MIRROR)),
    )
}

impl Hosts {
    /// A session asking both catalogs at `server`, with a Discogs key.
    fn session(&self, server: CatalogServer) -> CatalogSession {
        let client = Arc::new(self.providers.discogs_client("the-key".to_string(), None));
        CatalogSession::with_servers(
            Some(client),
            AskedServers::new(Some(server), Some(server)),
            self.providers.clone(),
        )
    }

    /// The host of `server`, and the one of the other server.
    fn picked_and_other(&self, server: CatalogServer) -> (&FakeHost, &FakeHost) {
        match server {
            CatalogServer::Mirror => (&self.mirror, &self.official),
            CatalogServer::Official => (&self.official, &self.mirror),
        }
    }
}

const SERVERS: [CatalogServer; 2] = [CatalogServer::Mirror, CatalogServer::Official];

fn barcode() -> SearchQuery {
    SearchQuery::Barcode { barcode: BARCODE.to_string() }
}

/// The releases a barcode search of `catalog` finds, by their ids.
async fn search(session: &CatalogSession, catalog: LookupCatalog) -> Vec<String> {
    search_provider(session, catalog, &barcode(), CallClass::AWAITED)
        .await
        .expect("the server answers")
        .into_iter()
        .map(|result| result.release_id)
        .collect()
}

fn mb_answer(release_id: &str) -> String {
    mb_barcode_search_json(&[(release_id, "group", BARCODE)])
}

const NOTHING_AT_MUSICBRAINZ: &str = r#"{"releases":[]}"#;

/// What the picked server finds is the answer, and the other one is not asked.
async fn check_the_picked_server_answers(server: CatalogServer) {
    let hosts = hosts().await;
    let (picked, other) = hosts.picked_and_other(server);
    picked.route("/ws/2/release?", 200, mb_answer("found"));

    let found = search(&hosts.session(server), LookupCatalog::MusicBrainz).await;

    assert_eq!(found, ["found"], "{server:?}");
    assert_eq!(other.requests(), Vec::<String>::new(), "{server:?}");
}

#[tokio::test]
async fn the_picked_mirror_answers() {
    check_the_picked_server_answers(CatalogServer::Mirror).await;
}

#[tokio::test]
async fn the_picked_official_service_answers() {
    check_the_picked_server_answers(CatalogServer::Official).await;
}

/// Nothing found is the answer: the other server is not asked.
async fn check_an_empty_search_asks_no_other_server(server: CatalogServer) {
    let hosts = hosts().await;
    let (picked, other) = hosts.picked_and_other(server);
    picked.route("/ws/2/release?", 200, NOTHING_AT_MUSICBRAINZ);
    picked.route("/database/search", 200, r#"{"results":[]}"#);
    let session = hosts.session(server);

    for catalog in LookupCatalog::ALL {
        assert_eq!(search(&session, catalog).await, Vec::<String>::new(), "{server:?}");
    }

    assert_eq!(other.requests(), Vec::<String>::new(), "{server:?}");
}

#[tokio::test]
async fn a_search_the_mirror_finds_nothing_for_asks_no_other_server() {
    check_an_empty_search_asks_no_other_server(CatalogServer::Mirror).await;
}

#[tokio::test]
async fn a_search_an_official_service_finds_nothing_for_asks_no_other_server() {
    check_an_empty_search_asks_no_other_server(CatalogServer::Official).await;
}

/// A server that fails is a failure of the catalog.
async fn check_a_failed_search_fails(server: CatalogServer) {
    let waits =
        Arc::new(coven::PollingClock::new(Arc::new(coven::FixedClock::new(std::time::UNIX_EPOCH))));
    let hosts = hosts_over(Http::for_test().on_clock(waits)).await;
    let (picked, other) = hosts.picked_and_other(server);
    picked.route("/ws/2/release?", 500, "{}");

    let found = search_provider(
        &hosts.session(server),
        LookupCatalog::MusicBrainz,
        &barcode(),
        CallClass::AWAITED,
    )
    .await;

    assert!(found.is_err(), "{server:?}: {found:?}");
    assert_eq!(other.requests(), Vec::<String>::new(), "{server:?}");
}

#[tokio::test]
async fn a_search_the_mirror_fails_fails() {
    check_a_failed_search_fails(CatalogServer::Mirror).await;
}

#[tokio::test]
async fn a_search_an_official_service_fails_fails() {
    check_a_failed_search_fails(CatalogServer::Official).await;
}

/// A page the picked server answers 404 for is not asked of the other one.
async fn check_a_missing_page_is_asked_nowhere_else(server: CatalogServer) {
    let hosts = hosts().await;
    let (picked, other) = hosts.picked_and_other(server);
    picked.route("/ws/2/release/", 404, r#"{"error":"Not Found"}"#);
    let release = crate::records::LookupRef::new(LookupCatalog::MusicBrainz, "lacked");

    let read = hosts
        .session(server)
        .fetch_payloads(&release, crate::payloads::ReadDepth::Complete, CallClass::AWAITED)
        .await;

    assert!(read.as_ref().is_err_and(crate::CatalogError::is_absent), "{server:?}");
    assert_eq!(picked.count_containing("/ws/2/release/lacked"), 1, "{server:?}");
    assert_eq!(other.requests(), Vec::<String>::new(), "{server:?}");
}

#[tokio::test]
async fn a_page_the_mirror_lacks_is_asked_nowhere_else() {
    check_a_missing_page_is_asked_nowhere_else(CatalogServer::Mirror).await;
}

#[tokio::test]
async fn a_page_an_official_service_lacks_is_asked_nowhere_else() {
    check_a_missing_page_is_asked_nowhere_else(CatalogServer::Official).await;
}

/// musicbrainz.org turning everyone away is waited out where it is picked:
/// being turned away is no failure, and the mirror is not asked.
#[tokio::test]
async fn a_busy_musicbrainz_is_waited_for() {
    // Each wait passes as it is armed.
    let waits =
        Arc::new(coven::PollingClock::new(Arc::new(coven::FixedClock::new(std::time::UNIX_EPOCH))));
    let hosts = hosts_over(Http::for_test().on_clock(waits)).await;
    hosts.official.reroute_with_headers("/ws/2/release?", 503, "X-RateLimit-Zone: global\r\n");
    let session = hosts.session(CatalogServer::Official);

    let searching =
        bae_util::test_spawn::task(
            async move { search(&session, LookupCatalog::MusicBrainz).await },
        );
    hosts.official.wait_for_request("/ws/2/release?", 2).await;
    hosts.official.reroute("/ws/2/release?", 200, mb_answer("official"));

    assert_eq!(searching.await.expect("the search ends"), ["official"]);
    assert_eq!(hosts.mirror.requests(), Vec::<String>::new());
}

/// With the mirrors picked, the covers of releases are not asked of
/// discogs.com, though the library holds a key.
#[tokio::test]
async fn the_mirrors_picked_ask_discogs_com_no_picture() {
    let hosts = hosts().await;
    let session = hosts.session(CatalogServer::Mirror);
    let page = DiscogsPage::Release("70000001".to_string());

    let listed = session.discogs_pictures(&page, CallClass::AWAITED).await.unwrap();
    let covers = session.release_covers("70000001", None, CallClass::AWAITED).await.unwrap();

    assert!(listed.is_empty() && covers.is_empty(), "{listed:?} {covers:?}");
    assert_eq!(hosts.official.requests(), Vec::<String>::new());
    assert_eq!(hosts.mirror.requests(), Vec::<String>::new());
}

const ARTIST: &str = "the-artist";
const DISCOGS_ARTIST: &str = "17";
const LISTED_GROUP: &str = "listed-group";

/// Routes `host` to answer what bae asks about one person: their records,
/// each of their lists and the roles on it, a lacked album of each catalog's
/// list, a lacked work, and the two searches.
fn answer_about_people(host: &FakeHost) {
    let group = serde_json::json!({ "id": LISTED_GROUP, "title": "Album Title" });
    let release = crate::test_releases::mb_release_with_works(
        "listed-release",
        LISTED_GROUP,
        &["Track Title"],
        &[1_000],
    );
    let routes: [(&str, serde_json::Value); 13] = [
        (
            "/ws/2/artist/the-artist?inc=url-rels",
            serde_json::json!({ "id": ARTIST, "name": "Artist Name", "relations": [] }),
        ),
        ("/ws/2/artist/the-artist?inc=release-group-rels", serde_json::json!({ "relations": [] })),
        (
            "/ws/2/artist?",
            serde_json::json!({ "artists": [{ "id": "found", "name": "Artist Name" }] }),
        ),
        (
            "/ws/2/release-group?artist=",
            serde_json::json!({ "release-group-count": 1, "release-groups": [group] }),
        ),
        ("/ws/2/work?artist=", serde_json::json!({ "work-count": 0, "works": [] })),
        ("/ws/2/recording?query=", serde_json::json!({ "recordings": [] })),
        ("/ws/2/work/the-work", serde_json::json!({ "id": "the-work", "title": "Work Title" })),
        (
            "/ws/2/release?release-group=",
            serde_json::json!({ "release-count": 1, "releases": [{ "id": "listed-release" }] }),
        ),
        ("/ws/2/release/listed-release", release),
        (
            "/artists/17/releases",
            serde_json::json!({
                "pagination": { "pages": 1, "items": 1 },
                "releases": [{ "id": 9, "type": "master", "title": "Album Title", "role": "Main" }],
            }),
        ),
        (
            "/artists/17",
            serde_json::json!({ "id": 17, "name": "Artist Name", "profile": "A profile." }),
        ),
        (
            "/database/search",
            serde_json::json!({ "results": [{ "id": 17, "title": "Artist Name" }] }),
        ),
        (
            "/releases/70000001",
            serde_json::from_str(&crate::test_releases::discogs_release_json("70000001"))
                .expect("the release is JSON"),
        ),
    ];
    for (needle, body) in routes {
        host.route(needle, 200, body.to_string());
    }
}

/// A session with `server` picked for each catalog, holding the stored key
/// where `keyed`.
fn session_over(hosts: &Hosts, server: CatalogServer, keyed: bool) -> CatalogSession {
    let client =
        keyed.then(|| Arc::new(hosts.providers.discogs_client("the-key".to_string(), None)));
    let picked = AskedServers::new(Some(server), Some(server));
    CatalogSession::with_servers(client, picked, hosts.providers.clone())
}

/// What each source says of the person who links both records.
async fn person_sources(session: &CatalogSession) -> Vec<(FetchedSource, SourceState)> {
    let request = PersonSourcesRequest {
        musicbrainz: Some(ARTIST.to_string()),
        discogs: Some(DISCOGS_ARTIST.to_string()),
        languages: vec!["en".to_string()],
    };
    let (states, _state) = tokio::sync::watch::channel(SourcesSnapshot::asking(&request));
    session.ask_person_sources(request, &states, CallClass::AWAITED).await;
    let sources = states.borrow().sources.clone();
    sources
}

/// The names the Link sheet's search of `catalog` finds, or its state.
async fn linkable(session: &CatalogSession, catalog: LookupCatalog) -> CatalogSearchState {
    let searching = CatalogSearchState::Searching { musicbrainz_busy: false };
    let (states, _state) = tokio::sync::watch::channel(searching);
    session.ask_artist_search(catalog, "Artist Name", &states).await;
    let found = states.borrow().clone();
    found
}

/// The catalogs whose people an artist picker's search finds.
async fn picked_from(session: &CatalogSession) -> Vec<LookupCatalog> {
    let searching = CatalogPeopleState::Searching { musicbrainz_busy: false };
    let (states, _state) = tokio::sync::watch::channel(searching);
    session.ask_people_search("Artist Name", &states).await;
    let found = states.borrow().clone();
    found.people().iter().map(|person| person.catalog).collect()
}

/// Ask everything bae asks about people, and check that the person's data is
/// what comes back.
async fn check_people_are_answered(session: &CatalogSession) {
    for (source, state) in person_sources(session).await {
        let SourceState::Answered(values) = state else {
            panic!("{source:?} did not answer: {state:?}");
        };
        match source {
            FetchedSource::MusicBrainz => assert_eq!(values.name.as_deref(), Some("Artist Name")),
            FetchedSource::Discogs => {
                assert_eq!(values.bios.get("en").map(String::as_str), Some("A profile."));
            }
            FetchedSource::Wikipedia | FetchedSource::Commons => {}
        }
    }
    for list in ArtistList::ALL {
        let artist = match list.catalog() {
            LookupCatalog::MusicBrainz => ARTIST,
            LookupCatalog::Discogs => DISCOGS_ARTIST,
        };
        let read = session.read_artist_list(list, artist, 0, CallClass::AWAITED).await;
        assert_eq!(read.expect("the list answers").next, ListNext::Done, "{list:?}");
    }
    let targets = BTreeMap::from([("recording".to_string(), Vec::new())]);
    session
        .resolve_roles(RoleTargetKind::Recording, &targets, CallClass::AWAITED)
        .await
        .expect("the roles resolve");
    for item in [LISTED_GROUP, "release:70000001"] {
        let key = ListedAlbumKey::of(item);
        session.read_listed_album(&key, CallClass::AWAITED).await.expect("the album answers");
    }
    session.read_listed_work("the-work", CallClass::AWAITED).await.expect("the work answers");
    for catalog in LookupCatalog::ALL {
        let found = linkable(session, catalog).await;
        assert!(
            matches!(&found, CatalogSearchState::Found { matches, .. } if matches.len() == 1),
            "{catalog:?}: {found:?}"
        );
    }
    assert_eq!(picked_from(session).await, LookupCatalog::ALL);
}

/// With the mirrors picked, what bae asks about people goes to them: none of it
/// to musicbrainz.org or discogs.com, and the key to neither mirror.
async fn check_people_are_asked_at_the_mirrors(keyed: bool) {
    let hosts = hosts().await;
    answer_about_people(&hosts.mirror);

    check_people_are_answered(&session_over(&hosts, CatalogServer::Mirror, keyed)).await;

    assert_eq!(hosts.official.requests(), Vec::<String>::new());
    let keys: Vec<_> = hosts.mirror.authorizations().into_iter().flatten().collect();
    assert_eq!(keys, Vec::<String>::new());
}

#[tokio::test]
async fn people_are_asked_at_the_mirrors_without_a_key() {
    check_people_are_asked_at_the_mirrors(false).await;
}

#[tokio::test]
async fn people_are_asked_at_the_mirrors_with_a_key_they_are_not_sent() {
    check_people_are_asked_at_the_mirrors(true).await;
}

#[tokio::test]
async fn people_are_asked_at_the_catalogs_own_services_where_those_are_picked() {
    let hosts = hosts().await;
    answer_about_people(&hosts.official);

    check_people_are_answered(&session_over(&hosts, CatalogServer::Official, true)).await;

    assert_eq!(hosts.mirror.requests(), Vec::<String>::new());
    assert_eq!(hosts.official.count_containing("/artists/17/releases"), 1);
    assert!(hosts.official.authorizations().contains(&Some("Discogs token=the-key".to_string())));
}

#[tokio::test]
async fn people_of_discogs_com_picked_without_a_key_say_that_it_needs_one() {
    let hosts = hosts().await;
    answer_about_people(&hosts.official);
    let session = session_over(&hosts, CatalogServer::Official, false);

    let sources = person_sources(&session).await;
    let list =
        session.read_artist_list(ArtistList::Discogs, DISCOGS_ARTIST, 0, CallClass::AWAITED).await;
    let album = session
        .read_listed_album(&ListedAlbumKey::of("release:70000001"), CallClass::AWAITED)
        .await;

    assert!(sources.contains(&(FetchedSource::Discogs, SourceState::NeedsKey)), "{sources:?}");
    assert!(matches!(list, Err(CatalogError::DiscogsNotConfigured)), "{list:?}");
    assert!(matches!(album, Err(CatalogError::DiscogsNotConfigured)));
    assert_eq!(linkable(&session, LookupCatalog::Discogs).await, CatalogSearchState::NeedsKey);
    assert_eq!(picked_from(&session).await, [LookupCatalog::MusicBrainz]);
    assert_eq!(hosts.official.count_containing("/artists/17"), 0);
}

// A mirror's 404 for an artist says that its data lacks them.

/// The artist whose list `list` is.
fn artist_of(list: ArtistList) -> &'static str {
    match list.catalog() {
        LookupCatalog::MusicBrainz => ARTIST,
        LookupCatalog::Discogs => DISCOGS_ARTIST,
    }
}

#[tokio::test]
async fn the_first_call_of_a_list_of_an_artist_a_mirror_lacks_fails_as_absent() {
    let hosts = hosts().await;
    let session = session_over(&hosts, CatalogServer::Mirror, false);

    for list in ArtistList::ALL {
        let first = session.read_artist_list(list, artist_of(list), 0, CallClass::AWAITED).await;
        assert!(first.as_ref().is_err_and(CatalogError::is_absent), "{list:?}: {first:?}");
    }
}

#[tokio::test]
async fn a_later_call_of_a_list_of_an_artist_a_mirror_lacks_starts_it_again() {
    let hosts = hosts().await;
    let session = session_over(&hosts, CatalogServer::Mirror, false);

    for list in ArtistList::ALL {
        let later = session.read_artist_list(list, artist_of(list), 2, CallClass::AWAITED).await;
        assert_eq!(later.expect("the list starts again").next, ListNext::Start, "{list:?}");
    }
}

#[tokio::test]
async fn the_sources_of_an_artist_a_mirror_lacks_are_asked_again() {
    let hosts = hosts().await;
    let session = session_over(&hosts, CatalogServer::Mirror, false);

    for _ in 0..2 {
        let states: Vec<_> =
            person_sources(&session).await.into_iter().map(|(_, state)| state).collect();
        assert_eq!(states, vec![SourceState::NotInMirror; 4]);
    }

    assert_eq!(hosts.mirror.count_containing("/ws/2/artist/the-artist?inc=url-rels"), 2);
    let documents = |target: &String| target.ends_with("/artists/17");
    assert_eq!(hosts.mirror.requests().iter().filter(|target| documents(target)).count(), 2);
    assert_eq!(hosts.official.requests(), Vec::<String>::new());
}

/// An artist that a catalog's own service lacks has nothing to give, lists
/// nothing, and is not asked again while bae runs.
#[tokio::test]
async fn an_artist_a_catalogs_own_service_lacks_has_nothing_to_give() {
    let hosts = hosts().await;
    let session = session_over(&hosts, CatalogServer::Official, true);

    let list = session
        .read_artist_list(ArtistList::MusicBrainzAlbums, ARTIST, 0, CallClass::AWAITED)
        .await;
    assert_eq!(list.expect("an empty list").next, ListNext::Done);
    for _ in 0..2 {
        for (source, state) in person_sources(&session).await {
            let nothing = SourceState::Answered(SourceValues::default());
            assert_eq!(state, nothing, "{source:?}");
        }
    }

    assert_eq!(hosts.official.count_containing("/ws/2/artist/the-artist?inc=url-rels"), 1);
}

/// A mirror is never sent the Discogs key, and discogs.com is.
#[tokio::test]
async fn a_mirror_is_sent_no_key() {
    let hosts = hosts().await;
    hosts.mirror.route("/database/search", 200, r#"{"results":[]}"#);
    hosts.official.route("/database/search", 200, discogs_search_json("70000001", BARCODE));
    let client = Arc::new(hosts.providers.discogs_client("the-key".to_string(), None));

    for server in SERVERS {
        let picked = AskedServers::new(None, Some(server));
        let session =
            CatalogSession::with_servers(Some(client.clone()), picked, hosts.providers.clone());
        search(&session, LookupCatalog::Discogs).await;
    }

    assert_eq!(hosts.mirror.authorizations(), [None]);
    assert_eq!(hosts.official.authorizations(), [Some("Discogs token=the-key".to_string())]);
}

/// A read of a Discogs release with no server of Discogs to ask says why: the
/// person switched Discogs off, or discogs.com is picked and wants a key.
#[tokio::test]
async fn a_read_with_no_server_of_discogs_says_why() {
    let providers = Providers::new(Http::for_test(), bae_diagnostics::Diagnostics::noop());
    let release = crate::records::LookupRef::new(LookupCatalog::Discogs, "1");
    let read = |discogs: Option<CatalogServer>| {
        let asked = AskedServers::new(None, discogs);
        let session = CatalogSession::with_servers(None, asked, providers.clone());
        let release = release.clone();
        async move {
            session
                .fetch_payloads(
                    &release,
                    crate::payloads::ReadDepth::Complete,
                    CallClass::REQUESTED,
                )
                .await
        }
    };

    let off = read(None).await;
    assert!(
        matches!(off, Err(crate::CatalogError::SwitchedOff { catalog: Catalog::Discogs })),
        "{off:?}"
    );
    let keyless = read(Some(CatalogServer::Official)).await;
    assert!(matches!(keyless, Err(crate::CatalogError::DiscogsNotConfigured)), "{keyless:?}");
}
