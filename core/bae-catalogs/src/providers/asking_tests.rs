//! Which server a request goes to, and that no other one is asked.

use crate::catalog::{Catalog, LookupCatalog};
use crate::discogs::client::Discogs;
use crate::musicbrainz::{DiscogsPage, MusicBrainz};
use crate::providers::{CatalogSession, Providers};
use crate::rate_limiter::CallClass;
use crate::search::{search_provider, SearchQuery};
use crate::servers::{AskedServers, CatalogServer};
use crate::test_releases::{discogs_search_json, mb_barcode_search_json};
use crate::wikidata::Wikidata;
use bae_util::http::Http;
use bae_util::test_host::FakeHost;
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
    let waits = Arc::new(coven::PollingClock::new(Arc::new(coven::FixedClock::new(
        std::time::UNIX_EPOCH,
    ))));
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

/// The mirrors don't answer a search for people, so the catalogs' own
/// services do whatever is picked: discogs.com where the library holds a key.
async fn check_people_are_searched_on_the_own_services(keyed: bool) {
    let hosts = hosts().await;
    hosts.official.route("/ws/2/artist", 200, r#"{"artists":[]}"#);
    hosts.official.route("/database/search", 200, r#"{"results":[]}"#);
    let client =
        keyed.then(|| Arc::new(hosts.providers.discogs_client("the-key".to_string(), None)));
    let picked = AskedServers::new(Some(CatalogServer::Mirror), Some(CatalogServer::Mirror));
    let session = CatalogSession::with_servers(client, picked, hosts.providers.clone());
    let (states, _state) =
        tokio::sync::watch::channel(crate::artist_search::CatalogPeopleState::Searching {
            musicbrainz_busy: false,
        });

    session.ask_people_search("Test Artist", &states).await;

    assert_eq!(hosts.official.count_containing("/ws/2/artist"), 1, "keyed: {keyed}");
    let discogs = hosts.official.count_containing("/database/search");
    assert_eq!(discogs, usize::from(keyed), "keyed: {keyed}");
    assert_eq!(hosts.mirror.requests(), Vec::<String>::new(), "keyed: {keyed}");
}

#[tokio::test]
async fn people_are_searched_on_musicbrainz_org_without_a_key() {
    check_people_are_searched_on_the_own_services(false).await;
}

#[tokio::test]
async fn people_are_searched_on_both_own_services_with_a_key() {
    check_people_are_searched_on_the_own_services(true).await;
}

/// A person's page asks the catalogs' own services too, whatever is picked:
/// discogs.com where the library holds a key.
async fn check_a_persons_records_are_asked_on_the_own_services(keyed: bool) {
    let hosts = hosts().await;
    let client =
        keyed.then(|| Arc::new(hosts.providers.discogs_client("the-key".to_string(), None)));
    let picked = AskedServers::new(Some(CatalogServer::Mirror), Some(CatalogServer::Mirror));
    let session = CatalogSession::with_servers(client, picked, hosts.providers.clone());
    let request = crate::person_sources::PersonSourcesRequest {
        musicbrainz: Some("the-artist".to_string()),
        discogs: Some("17".to_string()),
        languages: vec!["en".to_string()],
    };
    let (states, _state) =
        tokio::sync::watch::channel(crate::person_sources::SourcesSnapshot::asking(&request));

    session.ask_person_sources(request, &states, CallClass::AWAITED).await;

    assert_eq!(hosts.official.count_containing("/ws/2/artist/the-artist"), 1, "keyed: {keyed}");
    let discogs = hosts.official.count_containing("/artists/17");
    assert_eq!(discogs, usize::from(keyed), "keyed: {keyed}");
    assert_eq!(hosts.mirror.requests(), Vec::<String>::new(), "keyed: {keyed}");
}

#[tokio::test]
async fn a_persons_records_are_asked_on_musicbrainz_org_without_a_key() {
    check_a_persons_records_are_asked_on_the_own_services(false).await;
}

#[tokio::test]
async fn a_persons_records_are_asked_on_both_own_services_with_a_key() {
    check_a_persons_records_are_asked_on_the_own_services(true).await;
}

/// A mirror is never sent the Discogs key, and discogs.com is.
#[tokio::test]
async fn a_mirror_is_sent_no_key() {
    let mirror = authorizations_of(r#"{"results":[]}"#.to_string()).await;
    let official = authorizations_of(discogs_search_json("70000001", BARCODE)).await;
    let http = Http::for_test()
        .serve("api.discogs.com", &official.origin)
        .serve("mirror.test", &mirror.origin);
    let providers = providers_over(http);
    let client = Arc::new(providers.discogs_client("the-key".to_string(), None));

    for server in SERVERS {
        let picked = AskedServers::new(None, Some(server));
        let session = CatalogSession::with_servers(Some(client.clone()), picked, providers.clone());
        search(&session, LookupCatalog::Discogs).await;
    }

    assert_eq!(mirror.seen(), [None]);
    assert_eq!(official.seen(), [Some("Discogs token=the-key".to_string())]);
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

/// A host that records each request's `Authorization` header and answers it
/// with one body.
struct Recording {
    origin: String,
    seen: Arc<std::sync::Mutex<Vec<Option<String>>>>,
}

impl Recording {
    fn seen(&self) -> Vec<Option<String>> {
        self.seen.lock().unwrap().clone()
    }
}

async fn authorizations_of(body: String) -> Recording {
    let seen: Arc<std::sync::Mutex<Vec<Option<String>>>> = Arc::default();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("the host binds");
    let origin = format!("http://{}", listener.local_addr().expect("the host has an address"));
    let record = seen.clone();
    let app = axum::Router::new().fallback(move |request: axum::extract::Request| {
        let authorization = request
            .headers()
            .get("authorization")
            .map(|value| value.to_str().expect("an ASCII header").to_string());
        record.lock().unwrap().push(authorization);
        let body = body.clone();
        async move { ([(axum::http::header::CONTENT_TYPE, "application/json")], body) }
    });
    #[expect(clippy::disallowed_methods, reason = "test support: the host ends with its test")]
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("the host serves until the test ends");
    });
    Recording { origin, seen }
}
