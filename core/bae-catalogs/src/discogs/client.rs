use crate::catalog::LookupCatalog;
use crate::discogs::documents::{
    names_without_suffix, optional_id, parse_discogs_master_json, parse_discogs_release_json,
};
use crate::discogs::models::{DiscogsMaster, DiscogsRelease};
use crate::discogs::remote_cover_from_urls;
use crate::rate_limiter::{CallClass, CallWork, RateAnswer, RateLimiter, WindowCount};
use crate::records::MetadataRef;
use crate::remote_image::RemoteCover;
use bae_diagnostics::{error_kind, Diagnostics, ErrorFields, TypedError};
use bae_util::error_text::CauseChain;
use bae_util::http::{is_cacheable, CachedResponse, Http, TransportFailure};
use bae_util::retry::{retry_with_backoff_if, Repeat, RetryPolicy};
use bae_util::session_cache::{SessionCache, PROVIDER_RESPONSE_CAPACITY};
use bae_util::turns::KeyedTurns;
use reqwest::header::{HeaderMap, HeaderValue};
use reqwest::StatusCode;
use serde::Deserialize;
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use thiserror::Error;
use tracing::{debug, warn};

/// The span Discogs counts requests over. It throttles by source address to
/// 60 authenticated requests in any sixty seconds, counted as they arrive, and
/// turns away one over that with a 429 (<https://www.discogs.com/developers>).
const DISCOGS_WINDOW: Duration = Duration::from_secs(60);

/// Fifty requests a minute: a sixth under the sixty Discogs takes. Requests
/// are spaced as they leave but counted as they arrive, and the network does
/// not take each the same time, so two can arrive closer than they left. At
/// the full rate any such pair puts a sixty-first request in some minute; at
/// this one, that takes one request's trip running twelve seconds longer than
/// another's. The headroom left is also what another client on the same
/// address can use before the window's count slows this one (see
/// [`RateLimiter`]).
const DISCOGS_REQUEST_INTERVAL: Duration = Duration::from_millis(1200);

/// How Discogs is asked again after a server error or a lost connection: the
/// first repeat waits two seconds and each after it doubles, jittered, up to
/// twenty — about fourteen seconds in all before the lookup is given up. A
/// 429 is not repeated here: the limiter holds every request until Discogs's
/// window has room again, and then the request is sent again (see
/// [`DiscogsClient::send`]).
const RETRY: RetryPolicy =
    RetryPolicy::exponential(4, Duration::from_secs(2), Duration::from_secs(20));

/// Where Discogs's own API is asked.
const OFFICIAL_BASE_URL: &str = "https://api.discogs.com";

/// One source of Discogs's API, as bae asks it, whatever key a request
/// carries: its address, the transport requests go out on, the one rate limit
/// every request waits for, and the answers already had. The app builds one
/// for discogs.com and one for our mirror when it starts; each
/// [`DiscogsClient`] asks through one.
///
/// A release, master or artist document does not vary with the key that asked
/// for it, so the answers are kept here rather than per client. What a key
/// itself is worth does, which is why the key check does not read from here.
pub struct Discogs {
    http: Http,
    /// The address every request's path follows.
    base_url: String,
    limiter: RateLimiter,
    /// Every stable answer kept, keyed by the full request URL.
    responses: SessionCache<CachedResponse>,
    /// The turns callers take at each address, one for each call class: the
    /// limiter admits one class's calls alike, while a call a person awaits
    /// would otherwise wait behind a background one.
    asking: KeyedTurns<(String, CallClass)>,
    /// Hears of a request that fails on a fault in bae's own code.
    diagnostics: Diagnostics,
}

impl Discogs {
    /// Discogs's own API.
    pub fn new(http: Http, diagnostics: Diagnostics) -> Self {
        let clock = http.clock().clone();
        let limiter = RateLimiter::counted(DISCOGS_REQUEST_INTERVAL, DISCOGS_WINDOW, clock);
        Self::with_limiter(http, OFFICIAL_BASE_URL.to_string(), limiter, diagnostics)
    }

    /// Our mirror of Discogs at `address`, which answers Discogs's paths,
    /// takes no key and has no wait between requests.
    pub fn mirror(http: Http, address: &str, diagnostics: Diagnostics) -> Self {
        let clock = http.clock().clone();
        let limiter = RateLimiter::counted(Duration::ZERO, DISCOGS_WINDOW, clock);
        Self::with_limiter(http, address.to_string(), limiter, diagnostics)
    }

    /// One whose requests are not spaced and whose window holds nothing: a
    /// test's fake service has no rate to keep to.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn for_test(http: Http) -> Self {
        let clock = http.clock().clone();
        let limiter = RateLimiter::counted(Duration::ZERO, Duration::ZERO, clock);
        Self::with_limiter(http, OFFICIAL_BASE_URL.to_string(), limiter, Diagnostics::noop())
    }

    /// [`Self::for_test`] for the mirror at `address`.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn mirror_for_test(http: Http, address: &str) -> Self {
        let clock = http.clock().clone();
        let limiter = RateLimiter::counted(Duration::ZERO, Duration::ZERO, clock);
        Self::with_limiter(http, address.to_string(), limiter, Diagnostics::noop())
    }

    fn with_limiter(
        http: Http,
        base_url: String,
        limiter: RateLimiter,
        diagnostics: Diagnostics,
    ) -> Self {
        Self {
            http,
            base_url,
            limiter,
            responses: SessionCache::new("Discogs response cache", PROVIDER_RESPONSE_CAPACITY),
            asking: KeyedTurns::new("Discogs requests"),
            diagnostics,
        }
    }

    fn release_url(&self, id: &str) -> String {
        format!("{}/releases/{id}", self.base_url)
    }

    fn master_url(&self, master_id: &str) -> String {
        format!("{}/masters/{master_id}", self.base_url)
    }

    fn artist_url(&self, artist_id: &str) -> String {
        format!("{}/artists/{artist_id}", self.base_url)
    }

    fn search_url(&self) -> String {
        format!("{}/database/search", self.base_url)
    }

    /// Admit the calls of `works` ahead of every other, and no other work's.
    pub(crate) fn await_work(&self, works: &std::collections::BTreeSet<CallWork>) {
        self.limiter.set_awaited_work(works);
    }

    /// Put `body` where a request for `url` would look for it.
    #[cfg(any(test, feature = "test-utils"))]
    fn seed_response(&self, url: &str, status: u16, body: String) {
        self.responses.put(bae_util::http::response_key(url), CachedResponse { status, body });
    }

    /// Pre-populate a release document, so a test can drive `prepare_release`
    /// without an HTTP call. `raw_json` is the endpoint's own answer: it is
    /// what the fetch extracts the stored release from and what the client
    /// parses here, so the two cannot disagree.
    ///
    /// Each artist the release credits that no answer is seeded for is an
    /// artist Discogs does not have, so a write that looks up the people the
    /// release credits learns nothing of them instead of failing on the test
    /// transport.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn seed_release_cache(&self, id: &str, raw_json: String) {
        crate::test_releases::seed_named_artists_absent(
            &self.responses,
            &raw_json,
            &["artists", "extraartists"],
            |artist_id| self.artist_url(artist_id),
        );
        self.seed_response(&self.release_url(id), 200, raw_json);
    }

    /// Pre-populate a master document, for a synthetic `DiscogsRelease` that
    /// carries a `master_id` — the worker's cross-reference fetch then resolves
    /// through it.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn seed_master_cache(&self, master_id: &str, raw_json: String) {
        self.seed_response(&self.master_url(master_id), 200, raw_json);
    }

    /// Pre-populate the artist document of `artist_id` with `raw_json`.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn seed_artist_response(&self, artist_id: &str, raw_json: String) {
        self.seed_response(&self.artist_url(artist_id), 200, raw_json);
    }

    /// Pre-populate the answer for `artist_id` as an artist Discogs does not
    /// have (404), which the person's sources read as nothing to give.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn seed_artist_absent(&self, artist_id: &str) {
        self.seed_response(&self.artist_url(artist_id), 404, String::new());
    }

    /// Pre-populate the answer for `artist_id` as a Discogs that is down
    /// (503), which the person's sources read as Discogs out of reach for now.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn seed_artist_down(&self, artist_id: &str) {
        self.seed_response(&self.artist_url(artist_id), 503, String::new());
    }

    /// Pre-populate an artist document whose image list yields `image_url`.
    /// `None` is the 404 the endpoint gives for an artist it does not have,
    /// which the image lookup reads as "no image".
    #[cfg(any(test, feature = "test-utils"))]
    pub fn seed_artist_image_response(&self, artist_id: &str, image_url: Option<String>) {
        let url = self.artist_url(artist_id);
        match image_url {
            Some(uri) => self.seed_response(
                &url,
                200,
                serde_json::json!({
                    "id": artist_id.parse::<u64>().expect("a Discogs artist id is a number"),
                    "name": "Artist Name",
                    "images": [{ "type": "primary", "uri": uri }],
                })
                .to_string(),
            ),
            None => self.seed_artist_absent(artist_id),
        }
    }
}

#[derive(Error)]
pub enum DiscogsError {
    /// The request never reached a usable response — connection, DNS, timeout, a
    /// dropped or unreadable body. Transport-level and worth retrying. Prints
    /// every cause below reqwest's own text, which names none of them.
    #[error("Discogs transport error: {}", CauseChain(.0))]
    Transport(#[from] reqwest::Error),
    /// Discogs returned an HTTP error status not otherwise carved out below (not
    /// 404 / 401). Distinct from `Transport` so the retry policy can repeat a
    /// 5xx but not a 4xx, which is the server's permanent answer to this request.
    /// A 429 never ends here: the request waits for Discogs's window and is
    /// sent again.
    ///
    /// `told_wait` is how long the response's `Retry-After` asked bae to wait
    /// before asking again, when it stated one.
    #[error("Discogs returned an error response (status {status})")]
    Provider { status: StatusCode, told_wait: Option<Duration> },
    #[error("Invalid API key")]
    InvalidApiKey,
    #[error("Release not found")]
    NotFound,
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

impl std::fmt::Debug for DiscogsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        bae_util::error_text::debug_as_text(f, "DiscogsError", self)
    }
}

impl TypedError for DiscogsError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            DiscogsError { Transport, Provider, InvalidApiKey, NotFound, Serialization }
        ));
        match self {
            Self::Transport(error) => fields.cause(error),
            Self::Provider { .. }
            | Self::InvalidApiKey
            | Self::NotFound
            | Self::Serialization(_) => {}
        }
    }
}

impl DiscogsError {
    /// Whether this is a request that could not be made, which is a fault in
    /// bae's code.
    fn is_unmakeable_request(&self) -> bool {
        matches!(self, Self::Transport(error)
            if TransportFailure::of(error) == TransportFailure::Unmakeable)
    }

    /// An HTTP 401 — the configured token is bad. Callers mark the stored key
    /// `Rejected` on this, so the UI can prompt for a new one.
    pub fn is_invalid_api_key(&self) -> bool {
        matches!(self, DiscogsError::InvalidApiKey)
    }
}

/// The body on a success, and the error the status names otherwise, carrying
/// the wait the response asked for. A kept answer is a 2xx or a 404 and asks
/// for none.
fn classify_discogs_response(
    response: CachedResponse,
    told_wait: Option<Duration>,
) -> Result<String, DiscogsError> {
    if response.is_success() {
        return Ok(response.body);
    }

    // The status was read off a real response, so it is a code `StatusCode`
    // holds.
    match StatusCode::from_u16(response.status).expect("a response status is in range") {
        StatusCode::NOT_FOUND => Err(DiscogsError::NotFound),
        StatusCode::UNAUTHORIZED => Err(DiscogsError::InvalidApiKey),
        status => Err(DiscogsError::Provider { status, told_wait }),
    }
}

/// Retry only what a retry can fix: transport failures and Discogs server
/// errors. A request that could not be made and a redirect loop fail the same
/// way again. A 4xx `Provider` status is the server's permanent
/// answer to this exact request — retrying it burns a round trip and a
/// rate-limit wait per try to hear the same 4xx again.
///
/// Each repeat waits as long as the response asked, when it asked.
fn repeat_discogs(error: &DiscogsError) -> Repeat {
    match error {
        DiscogsError::Transport(error) => match TransportFailure::of(error) {
            TransportFailure::Unmakeable | TransportFailure::Redirected => Repeat::Never,
            TransportFailure::Timeout | TransportFailure::Status(_) | TransportFailure::Network => {
                Repeat::AfterBackoff
            }
        },
        DiscogsError::Provider { status, told_wait } => Repeat::for_status(*status, *told_wait),
        DiscogsError::InvalidApiKey | DiscogsError::NotFound | DiscogsError::Serialization(_) => {
            Repeat::Never
        }
    }
}

/// What a Discogs response that came back at `now` says of its rate: a 429
/// turns the request away, for as long as its `Retry-After` says when it
/// says; any other response counts the window in
/// `X-Discogs-Ratelimit-Remaining`.
fn discogs_rate_answer(status: StatusCode, headers: &HeaderMap, now: SystemTime) -> RateAnswer {
    if status == StatusCode::TOO_MANY_REQUESTS {
        return RateAnswer::Refused { wait: bae_util::http::told_wait(headers, now) };
    }
    headers
        .get("x-discogs-ratelimit-remaining")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse().ok())
        .map_or(RateAnswer::Silent, |remaining| {
            RateAnswer::Counted(WindowCount::Rolling { remaining })
        })
}

#[derive(Debug, Deserialize)]
struct SearchResponse {
    results: Vec<DiscogsSearchResult>,
    #[serde(default)]
    pagination: Option<SearchPagination>,
}

/// Where a page of search results sits among all of them.
#[derive(Debug, Deserialize)]
struct SearchPagination {
    pages: u32,
}

/// The most pages of a catalog-number search read. Discogs matches a number
/// inside longer ones, so a short number's search runs to many pages, and
/// every page is a request under the rate limit; the ones asked about here
/// fit in a few — `CL 719` returns 227 releases, three pages of 100.
const CATALOG_SEARCH_PAGES: u32 = 10;

/// Results per page of a catalog-number search: the most Discogs serves.
const CATALOG_SEARCH_PER_PAGE: &str = "100";
#[derive(Debug, Clone, Default)]
pub struct DiscogsSearchParams {
    /// Words matched anywhere on a release, sent as Discogs's `q`. An artist
    /// goes here rather than in Discogs's `artist` filter, which matches only
    /// the artist's main name: a record credited as "The Wailing Wailers" is
    /// filed under "The Wailers", and one tagged "The Melvins" under
    /// "Melvins", so the filter finds neither by the name on the record.
    pub text: Option<String>,
    pub release_title: Option<String>,
    pub year: Option<String>,
    pub label: Option<String>,
    pub catno: Option<String>,
    pub barcode: Option<String>,
}
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct DiscogsSearchResult {
    pub id: u64,
    pub title: String,
    pub year: Option<String>,
    /// The release's format entries. Absent from the response for a release
    /// with none.
    #[serde(default)]
    pub formats: Vec<crate::discogs::DiscogsFormat>,
    pub country: Option<String>,
    /// The labels' names followed by the companies', with nothing marking
    /// where the labels end, each without its disambiguation suffix.
    #[serde(default, deserialize_with = "names_without_suffix")]
    pub label: Option<Vec<String>>,
    /// The first label's catalog number only, whichever label's number the
    /// search matched.
    pub catno: Option<String>,
    /// Every barcode Discogs holds for the pressing, in the order it lists
    /// them. Absent from the response for a release with none.
    #[serde(default)]
    pub barcode: Vec<String>,
    #[serde(default, deserialize_with = "crate::serde_helpers::empty_string_as_none")]
    pub cover_image: Option<String>,
    #[serde(default, deserialize_with = "crate::serde_helpers::empty_string_as_none")]
    pub thumb: Option<String>,
    #[serde(default, deserialize_with = "optional_id")]
    pub master_id: Option<u64>,
    #[serde(rename = "type")]
    pub result_type: String,
}

impl DiscogsSearchResult {
    /// The best cover image the search result offers.
    pub fn remote_cover(&self) -> Option<RemoteCover> {
        remote_cover_from_urls(
            self.cover_image.as_deref(),
            self.thumb.as_deref(),
            MetadataRef::of_lookup(LookupCatalog::Discogs, self.id.to_string()).release_page(),
        )
    }
}

#[derive(Clone)]
/// What a Discogs call revealed about the stored key. Only a 401 or a success says
/// anything — a network or rate-limit error tells us nothing about the key itself.
pub enum DiscogsKeySignal {
    Rejected,
    Accepted,
}

/// Invoked after every call a [`DiscogsClient`] makes, so the stored key's persisted
/// validation state tracks reality without each call site recording it. Injected by
/// the library manager's Discogs operation session.
pub type DiscogsValidationObserver = std::sync::Arc<dyn Fn(DiscogsKeySignal) + Send + Sync>;

/// One source of Discogs asked with one key, or with none.
pub struct DiscogsClient {
    discogs: Arc<Discogs>,
    /// The key each request carries; `None` for our mirror, which takes none
    /// and is never sent one.
    api_key: Option<String>,
    observer: Option<DiscogsValidationObserver>,
}
impl DiscogsClient {
    /// A client with no validation observer — for validating a candidate key
    /// before it's stored (the save path interprets that result directly).
    pub fn new(discogs: Arc<Discogs>, api_key: String) -> Self {
        Self::build(discogs, Some(api_key), None)
    }

    /// A client of our mirror, `discogs`, which sends no key.
    pub(crate) fn keyless(discogs: Arc<Discogs>) -> Self {
        Self::build(discogs, None, None)
    }

    /// A client that reports each call's outcome to `observer`, so a stored key
    /// re-validates as it's used.
    pub fn with_observer(
        discogs: Arc<Discogs>,
        api_key: String,
        observer: DiscogsValidationObserver,
    ) -> Self {
        Self::build(discogs, Some(api_key), Some(observer))
    }

    fn build(
        discogs: Arc<Discogs>,
        api_key: Option<String>,
        observer: Option<DiscogsValidationObserver>,
    ) -> Self {
        Self { discogs, api_key, observer }
    }

    /// Wrap one request in the client's own retry policy — a caller shouldn't
    /// have to know which of these failures are worth repeating. (MusicBrainz
    /// does the same.)
    ///
    /// A request that could not be made is a fault in bae's code, reported
    /// here as a bug under `label`, which names the kind of request.
    async fn retried<F, Fut, T>(&self, label: &'static str, f: F) -> Result<T, DiscogsError>
    where
        F: Fn() -> Fut,
        Fut: std::future::Future<Output = Result<T, DiscogsError>>,
    {
        let clock = self.discogs.http.clock().as_ref();
        let answer = retry_with_backoff_if(clock, RETRY, label, repeat_discogs, f).await;
        if let Err(error) = &answer {
            if error.is_unmakeable_request() {
                self.discogs.diagnostics.report_bug(label, error);
            }
        }
        answer
    }

    /// A 401 is the only error that proves the key is bad, and a success confirms it.
    /// A network or server error must NOT reject a good key.
    fn observe<T>(&self, result: &Result<T, DiscogsError>) {
        let Some(observer) = &self.observer else {
            return;
        };
        match result {
            Err(e) if e.is_invalid_api_key() => observer(DiscogsKeySignal::Rejected),
            Ok(_) => observer(DiscogsKeySignal::Accepted),
            _ => {}
        }
    }

    /// Every public request method routes through here, so an outcome folds into the
    /// key's validation state in exactly one place.
    async fn observed<T>(
        &self,
        fut: impl std::future::Future<Output = Result<T, DiscogsError>>,
    ) -> Result<T, DiscogsError> {
        let result = fut.await;
        self.observe(&result);
        result
    }

    /// The `Authorization` header's value, which carries the key.
    fn authorization(&self) -> Option<String> {
        self.api_key.as_ref().map(|key| format!("Discogs token={key}"))
    }

    fn get(&self, url: &str) -> reqwest::RequestBuilder {
        let request = self.discogs.http.get(url);
        match self.authorization() {
            Some(authorization) => request.header("Authorization", authorization),
            None => request,
        }
    }

    /// One request, straight to the wire: wait for the rate-limit slot, send,
    /// hand the limiter what the response says of Discogs's window, read the
    /// whole body, and read how long the response asked bae to wait before
    /// asking again. A 429 is Discogs's rate, not its answer: the limiter holds
    /// every request until the window has room, and this one is sent again
    /// then, however often that takes — so a rate limit never reaches a
    /// caller as a failed lookup.
    ///
    /// Only the token check sends this way unkept — its answer is about the
    /// key in the `Authorization` header, which no URL names, so a kept answer
    /// would be an answer to a different question.
    async fn send(
        &self,
        request: reqwest::Request,
        class: CallClass,
    ) -> Result<(CachedResponse, Option<Duration>), DiscogsError> {
        loop {
            let attempt = request.try_clone().expect("a Discogs request has no streamed body");
            let admitted = self.discogs.limiter.wait(class).await;
            let response = self.discogs.http.execute(attempt).await?;
            let answered_at = self.discogs.http.clock().now();
            let rate = discogs_rate_answer(response.status(), response.headers(), answered_at);
            admitted.answered(rate);
            if let RateAnswer::Refused { wait } = rate {
                warn!(
                    "Discogs turned a request away for its rate; holding every Discogs request \
                     {} before sending it again",
                    wait.map_or_else(|| format!("{DISCOGS_WINDOW:?}"), |wait| format!("{wait:?}"))
                );
                continue;
            }
            let status = response.status().as_u16();
            let told_wait = bae_util::http::told_wait(response.headers(), answered_at);
            let body = response.text().await?;
            return Ok((CachedResponse { status, body }, told_wait));
        }
    }

    /// Every content request's send point: a URL that already has an answer is
    /// answered from the cache without waiting for a rate-limit slot; otherwise
    /// the request is made, once for the callers of `class` asking at the same
    /// time, and a stable answer kept. Returns the body on a
    /// success, and the error the status names otherwise.
    async fn get_cached(
        &self,
        request: reqwest::RequestBuilder,
        class: CallClass,
    ) -> Result<String, DiscogsError> {
        let request = request.build()?;
        let key = request.url().to_string();

        let _turn = self.discogs.asking.take((key.clone(), class)).await;
        if let Some(cached) = self.discogs.responses.get_cloned(&key) {
            debug!("Discogs response cache hit for {}", key);
            return classify_discogs_response(cached, None);
        }

        let (response, told_wait) = self.send(request, class).await?;
        if is_cacheable(response.status) {
            self.discogs.responses.put(key, response.clone());
        }
        classify_discogs_response(response, told_wait)
    }

    /// [`Self::get_cached`], with the answer not kept: a page of an artist's
    /// releases, which the library stores, and which a later read asks again
    /// for what Discogs lists then.
    async fn get_unkept(
        &self,
        request: reqwest::RequestBuilder,
        class: CallClass,
    ) -> Result<String, DiscogsError> {
        let request = request.build()?;
        if let Some(cached) = self.discogs.responses.get_cloned(request.url().as_str()) {
            return classify_discogs_response(cached, None);
        }
        let (response, told_wait) = self.send(request, class).await?;
        classify_discogs_response(response, told_wait)
    }

    /// Check the API token with a request cheap enough to throw away.
    pub async fn validate_token(&self, class: CallClass) -> Result<(), DiscogsError> {
        // A key is checked here before it is stored. One that no header can
        // carry, such as one with a line break in it, is no key Discogs knows.
        if self.authorization().is_some_and(|value| HeaderValue::from_str(&value).is_err()) {
            return Err(DiscogsError::InvalidApiKey);
        }
        let url = self.discogs.search_url();
        let query_params = [("per_page", "1")];

        self.retried("Discogs token validation", || async {
            let request = self.get(&url).query(&query_params).build()?;
            let (response, told_wait) = self.send(request, class).await?;
            classify_discogs_response(response, told_wait).map(|_| ())
        })
        .await
    }

    /// Search on any combination of the supported parameters.
    pub async fn search_with_params(
        &self,
        params: &DiscogsSearchParams,
        class: CallClass,
    ) -> Result<Vec<DiscogsSearchResult>, DiscogsError> {
        self.observed(self.search_with_params_inner(params, class)).await
    }

    async fn search_with_params_inner(
        &self,
        params: &DiscogsSearchParams,
        class: CallClass,
    ) -> Result<Vec<DiscogsSearchResult>, DiscogsError> {
        use tracing::{debug, warn};
        let url = self.discogs.search_url();
        let mut query_params: Vec<(&str, &str)> = vec![("type", "release")];
        if let Some(ref text) = params.text {
            query_params.push(("q", text));
        }
        if let Some(ref title) = params.release_title {
            query_params.push(("release_title", title));
        }
        if let Some(ref year) = params.year {
            query_params.push(("year", year));
        }
        if let Some(ref label) = params.label {
            query_params.push(("label", label));
        }
        if let Some(ref catno) = params.catno {
            query_params.push(("catno", catno));
        }
        if let Some(ref barcode) = params.barcode {
            query_params.push(("barcode", barcode));
        }
        // A catalog-number search is read to its end: Discogs orders by
        // relevance, not by the number asked, so a release under exactly that
        // number can sit past the first page behind longer numbers holding it.
        let every_page = params.catno.is_some();
        if every_page {
            query_params.push(("per_page", CATALOG_SEARCH_PER_PAGE));
        }
        debug!("Discogs API: GET {} with params: {:?}", url, params);
        let page_of = |page: u32| {
            let query_params = &query_params;
            let url = &url;
            async move {
                let page = page.to_string();
                let mut query: Vec<(&str, &str)> = query_params.clone();
                if every_page {
                    query.push(("page", &page));
                }
                self.retried("Discogs search", || async {
                    let body = self
                        .get_cached(self.get(url).query(&query), class)
                        .await
                        .inspect_err(|error| match error {
                            DiscogsError::InvalidApiKey => warn!("Discogs invalid API key"),
                            DiscogsError::NotFound => warn!("Discogs API returned not found"),
                            DiscogsError::Transport(_) => {
                                warn!("Discogs API request failed: {error}")
                            }
                            DiscogsError::Provider { status, .. } => {
                                warn!("Discogs API error response (status {status})")
                            }
                            DiscogsError::Serialization(_) => {}
                        })?;
                    serde_json::from_str::<SearchResponse>(&body)
                        .map_err(DiscogsError::Serialization)
                })
                .await
            }
        };
        let mut search_response = page_of(1).await?;
        if every_page {
            let pages =
                search_response.pagination.as_ref().map_or(1, |pagination| pagination.pages);
            if pages > CATALOG_SEARCH_PAGES {
                warn!(
                    "Discogs catalog search for {:?} runs to {pages} pages; reading the first \
                     {CATALOG_SEARCH_PAGES}",
                    params.catno
                );
            }
            for page in 2..=pages.min(CATALOG_SEARCH_PAGES) {
                search_response.results.extend(page_of(page).await?.results);
            }
        }
        debug!("Discogs search returned {} total result(s)", search_response.results.len());
        for (i, result) in search_response.results.iter().enumerate().take(3) {
            debug!(
                "  Raw result {}: {} (type: {}, master_id: {:?})",
                i + 1,
                result.title,
                result.result_type,
                result.master_id
            );
        }
        let releases: Vec<_> =
            search_response.results.into_iter().filter(|r| r.result_type == "release").collect();
        debug!("  → {} release(s) after filtering", releases.len());
        Ok(releases)
    }
    /// A release, parsed, plus the raw JSON the API returned.
    pub async fn get_release(
        &self,
        id: &str,
        class: CallClass,
    ) -> Result<(DiscogsRelease, String), DiscogsError> {
        self.observed(self.get_release_inner(id, class)).await
    }

    async fn get_release_inner(
        &self,
        id: &str,
        class: CallClass,
    ) -> Result<(DiscogsRelease, String), DiscogsError> {
        let url = self.discogs.release_url(id);
        self.retried("Discogs release fetch", || async {
            let raw_json = self.get_cached(self.get(&url), class).await?;
            let release = parse_discogs_release_json(&raw_json)?;
            Ok((release, raw_json))
        })
        .await
    }

    /// The master's album metadata and raw JSON, without fetching any pressing.
    pub async fn get_master(
        &self,
        master_id: &str,
        class: CallClass,
    ) -> Result<(DiscogsMaster, String), DiscogsError> {
        self.observed(self.get_master_inner(master_id, class)).await
    }

    async fn get_master_inner(
        &self,
        master_id: &str,
        class: CallClass,
    ) -> Result<(DiscogsMaster, String), DiscogsError> {
        let url = self.discogs.master_url(master_id);
        self.retried("Discogs master fetch", || async {
            let raw_json = self.get_cached(self.get(&url), class).await?;
            let master = parse_discogs_master_json(&raw_json)?;
            Ok((master, raw_json))
        })
        .await
    }

    pub async fn get_artist_image(
        &self,
        artist_id: &str,
        class: CallClass,
    ) -> Result<Option<String>, DiscogsError> {
        self.observed(self.get_artist_image_inner(artist_id, class)).await
    }

    async fn get_artist_image_inner(
        &self,
        artist_id: &str,
        class: CallClass,
    ) -> Result<Option<String>, DiscogsError> {
        match self.get_artist_document(artist_id, class).await {
            Ok(artist) => Ok(artist.pictures.into_iter().next()),
            Err(DiscogsError::NotFound) => {
                warn!(
                    discogs_artist_id = %artist_id,
                    "Discogs artist image lookup returned not found"
                );
                Ok(None)
            }
            Err(error) => Err(error),
        }
    }
}

mod artist;
mod releases;
pub use artist::{DiscogsArtistDocument, DiscogsArtistMatch};
pub(crate) use releases::{DiscogsListedRelease, DiscogsReleasesPage};

#[cfg(test)]
#[path = "client_tests.rs"]
mod tests;
