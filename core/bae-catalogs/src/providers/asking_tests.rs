//! Which source a request goes to, and which one next.

use crate::catalog::{Catalog, LookupCatalog};
use crate::discogs::client::Discogs;
use crate::musicbrainz::MusicBrainz;
use crate::providers::{CatalogSession, Providers};
use crate::rate_limiter::CallClass;
use crate::search::{search_typed, SearchQuery};
use crate::sources::{AskedSources, CatalogService};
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
    /// A session asking each catalog's sources in the order of `order`, with a
    /// Discogs key.
    fn session(&self, order: [CatalogService; 2]) -> CatalogSession {
        let client = Arc::new(self.providers.discogs_client("the-key".to_string(), None));
        CatalogSession::with_sources(
            Some(client),
            AskedSources::new(order.to_vec(), order.to_vec()),
            self.providers.clone(),
        )
    }
}

const MIRROR_FIRST: [CatalogService; 2] = [CatalogService::Mirror, CatalogService::Official];
const OFFICIAL_FIRST: [CatalogService; 2] = [CatalogService::Official, CatalogService::Mirror];

/// The releases a typed barcode search of `catalog` finds, by their ids.
async fn search(session: &CatalogSession, catalog: LookupCatalog) -> Vec<String> {
    let query = SearchQuery::Barcode { barcode: BARCODE.to_string() };
    search_typed(session, catalog, &query, CallClass::AWAITED)
        .await
        .expect("a source answers")
        .into_iter()
        .map(|result| result.release_id)
        .collect()
}

fn mb_answer(release_id: &str) -> String {
    mb_barcode_search_json(&[(release_id, "group", BARCODE)])
}

const NOTHING_AT_MUSICBRAINZ: &str = r#"{"releases":[]}"#;

/// What the first source finds is the answer, and the next is not asked.
#[tokio::test]
async fn the_first_source_that_finds_something_answers() {
    let hosts = hosts().await;
    hosts.mirror.route("/ws/2/release?", 200, mb_answer("mirrored"));

    let found = search(&hosts.session(MIRROR_FIRST), LookupCatalog::MusicBrainz).await;

    assert_eq!(found, ["mirrored"]);
    assert_eq!(hosts.official.requests(), Vec::<String>::new());
}

/// A typed search asks the next source where the first finds nothing.
#[tokio::test]
async fn a_typed_search_asks_the_next_source_where_the_first_finds_nothing() {
    let hosts = hosts().await;
    hosts.mirror.route("/ws/2/release?", 200, NOTHING_AT_MUSICBRAINZ);
    hosts.official.route("/ws/2/release?", 200, mb_answer("official"));

    let found = search(&hosts.session(MIRROR_FIRST), LookupCatalog::MusicBrainz).await;

    assert_eq!(found, ["official"]);
    assert_eq!(hosts.mirror.count_containing("/ws/2/release?"), 1);
}

/// The order is the person's: the official service first, the mirror after it.
#[tokio::test]
async fn the_order_can_be_reversed() {
    let hosts = hosts().await;
    hosts.official.route("/ws/2/release?", 200, mb_answer("official"));

    let found = search(&hosts.session(OFFICIAL_FIRST), LookupCatalog::MusicBrainz).await;

    assert_eq!(found, ["official"]);
    assert_eq!(hosts.mirror.requests(), Vec::<String>::new());
}

/// A source that fails a request is followed by the next one, whose answer
/// counts, "nothing found" included.
#[tokio::test]
async fn a_source_that_fails_is_followed_by_the_next() {
    let hosts = hosts().await;
    hosts.mirror.route("/ws/2/release?", 500, "{}");
    hosts.official.route("/ws/2/release?", 200, NOTHING_AT_MUSICBRAINZ);

    let found = search(&hosts.session(MIRROR_FIRST), LookupCatalog::MusicBrainz).await;

    assert_eq!(found, Vec::<String>::new());
    assert!(hosts.official.count_containing("/ws/2/release?") >= 1);
}

/// A search fails when every source of the catalog fails it.
#[tokio::test]
async fn a_search_fails_when_every_source_fails_it() {
    let hosts = hosts().await;
    hosts.mirror.route("/ws/2/release?", 500, "{}");
    hosts.official.route("/ws/2/release?", 500, "{}");
    let query = SearchQuery::Barcode { barcode: BARCODE.to_string() };

    let found = search_typed(
        &hosts.session(MIRROR_FIRST),
        LookupCatalog::MusicBrainz,
        &query,
        CallClass::AWAITED,
    )
    .await;

    assert!(found.is_err(), "{found:?}");
}

/// musicbrainz.org asked first and turning everyone away is not waited for
/// while a mirror comes after it.
#[tokio::test]
async fn a_busy_musicbrainz_asked_first_gives_way_to_the_mirror() {
    let hosts = hosts().await;
    hosts.official.reroute_with_headers("/ws/2/release?", 503, "X-RateLimit-Zone: global\r\n");
    hosts.mirror.route("/ws/2/release?", 200, mb_answer("mirrored"));

    let found = search(&hosts.session(OFFICIAL_FIRST), LookupCatalog::MusicBrainz).await;

    assert_eq!(found, ["mirrored"]);
    assert_eq!(hosts.official.count_containing("/ws/2/release?"), 1);
}

/// Where the mirror fails a request and musicbrainz.org turns everyone away, in
/// either order, the search waits for musicbrainz.org: being turned away is no
/// failure.
async fn waits_for_a_busy_musicbrainz(order: [CatalogService; 2]) {
    // Each wait passes as it is armed.
    let waits =
        Arc::new(coven::PollingClock::new(Arc::new(coven::FixedClock::new(std::time::UNIX_EPOCH))));
    let hosts = hosts_over(Http::for_test().on_clock(waits)).await;
    hosts.mirror.route("/ws/2/release?", 500, "{}");
    hosts.official.reroute_with_headers("/ws/2/release?", 503, "X-RateLimit-Zone: global\r\n");
    let session = hosts.session(order);

    let searching =
        bae_util::test_spawn::task(
            async move { search(&session, LookupCatalog::MusicBrainz).await },
        );
    hosts.official.wait_for_request("/ws/2/release?", 2).await;
    hosts.official.reroute("/ws/2/release?", 200, mb_answer("official"));

    assert_eq!(searching.await.expect("the search ends"), ["official"]);
}

#[tokio::test]
async fn a_busy_musicbrainz_after_a_failed_mirror_is_waited_for() {
    waits_for_a_busy_musicbrainz(MIRROR_FIRST).await;
}

#[tokio::test]
async fn a_busy_musicbrainz_before_a_failed_mirror_is_waited_for() {
    waits_for_a_busy_musicbrainz(OFFICIAL_FIRST).await;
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
    let session = CatalogSession::with_sources(
        Some(client),
        AskedSources::new(Vec::new(), MIRROR_FIRST.to_vec()),
        providers,
    );

    let found = search(&session, LookupCatalog::Discogs).await;

    assert_eq!(found, ["70000001"]);
    assert_eq!(mirror.seen(), [None]);
    assert_eq!(official.seen(), [Some("Discogs token=the-key".to_string())]);
}

/// A read of a Discogs release with no source of Discogs to ask says why: the
/// person switched Discogs off, or discogs.com is on and wants a key.
#[tokio::test]
async fn a_read_with_no_source_of_discogs_says_why() {
    let providers = Providers::new(Http::for_test(), bae_diagnostics::Diagnostics::noop());
    let release = crate::records::LookupRef::new(LookupCatalog::Discogs, "1");
    let read = |discogs: Vec<CatalogService>| {
        let asked = AskedSources::new(Vec::new(), discogs);
        let session = CatalogSession::with_sources(None, asked, providers.clone());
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

    let off = read(Vec::new()).await;
    assert!(
        matches!(off, Err(crate::CatalogError::SwitchedOff { catalog: Catalog::Discogs })),
        "{off:?}"
    );
    let keyless = read(vec![CatalogService::Official]).await;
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
