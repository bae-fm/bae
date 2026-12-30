//! MusicBrainz API client.
//!
//! [`MusicBrainz`] builds, rate-limits, times out, and retries the MusicBrainz
//! web-service requests, caches their results, and exposes the lookup/search
//! entry points plus `MusicBrainzError`. The app builds one for each source it
//! has when it starts and hands them down, each with its own address. A
//! source's rate limit and response cache are that object's, so two objects
//! share nothing. A caller just awaits a lookup; the retry policy is this
//! module's, not theirs.
//!
//! The response shapes these requests deserialize into live in `types`,
//! re-exported here so callers keep using `crate::musicbrainz::Mb…` paths.

use std::collections::HashMap;
use std::time::Duration;

use crate::rate_limiter::{CallClass, CallWork, RateAnswer, RateLimiter, RowChange};
use bae_diagnostics::{error_kind, Diagnostics, ErrorFields, TypedError};
use bae_util::error_text::CauseChain;
use bae_util::http::{is_cacheable, CachedResponse, Http, TransportFailure};
use bae_util::session_cache::{SessionCache, PROVIDER_RESPONSE_CAPACITY};
use bae_util::turns::KeyedTurns;
use serde::Deserialize;
use thiserror::Error;
use tracing::{debug, warn};

mod artist;
mod lists;
pub mod pressing;
mod rate;
mod types;
pub use artist::{MbArtist, MbArtistKind, MbArtistMatch, MbArtistSays};
pub(crate) use lists::{
    MbListedRelease, MbListedReleaseGroup, MbListedWork, MbRoleRelation, MbRoleTarget, LIST_BATCH,
};
use rate::{mb_rate_answer, RATE_WINDOW, RATE_ZONE, REQUEST_INTERVAL};
pub use types::*;

/// Where MusicBrainz's own web service is asked.
const OFFICIAL_BASE_URL: &str = "https://musicbrainz.org/ws/2";

/// One source of MusicBrainz's web service, as bae asks it: its address, the
/// transport requests go out on, the rate limit they wait for, and the
/// answers already had.
pub struct MusicBrainz {
    http: Http,
    /// The address every request's path follows.
    base_url: String,
    limiter: RateLimiter,
    /// Every answer kept, keyed by the full request URL.
    responses: SessionCache<CachedResponse>,
    /// The turns callers take at each address, one for each call class: the
    /// limiter admits one class's calls alike, while a call a person awaits
    /// would otherwise wait behind a background one.
    asking: KeyedTurns<(String, CallClass)>,
    /// Hears of a request that fails on a fault in bae's own code.
    diagnostics: Diagnostics,
}

/// Whether an answer stays in the session's cache.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Keeping {
    Kept,
    Unkept,
}

/// How many recordings one search page answers — the most MusicBrainz serves
/// a page.
const RECORDING_SEARCH_PAGE: usize = 100;

/// The Discogs pages one URL lookup asks about, in the order the request
/// names them: each once, in one order whatever order they were handed in, so
/// asking about the same pages is the same request and finds its kept answer.
fn asked_pages(pages: &[DiscogsPage]) -> Vec<DiscogsPage> {
    let mut asked = pages.to_vec();
    asked.sort();
    asked.dedup();
    asked
}

/// The body on a success, and the error the status names otherwise, carrying
/// the wait the response asked for. A kept answer is a 2xx or a 404 and asks
/// for none.
fn mb_body(
    response: CachedResponse,
    told_wait: Option<Duration>,
) -> Result<String, MusicBrainzError> {
    response
        .into_body()
        .map_err(|status| MusicBrainzError::Provider { status: Some(status), told_wait })
}

/// What MusicBrainz can send, under a success status too, in place of the
/// document it was asked for.
#[derive(Deserialize)]
struct ErrorDocument {
    error: Option<String>,
}

/// A success's body, or the error MusicBrainz put in place of the document
/// asked for.
fn without_error_document(body: String) -> Result<String, MusicBrainzError> {
    let document: ErrorDocument = serde_json::from_str(&body)
        .map_err(|e| MusicBrainzError::Other(format!("Failed to parse JSON: {}", e)))?;
    match document.error {
        Some(error) => {
            warn!("MusicBrainz API returned error: {}", error);
            Err(MusicBrainzError::ErrorAnswer(error))
        }
        None => Ok(body),
    }
}

/// A MusicBrainz lookup failure, keeping the wire-level distinction the caller
/// needs in order to localize: a transport failure that produced no HTTP
/// response, a timeout, or an HTTP error *response* carrying a status. The status
/// is kept structured — flattening it into a formatted string here would destroy
/// it for every consumer. `Request`, `NothingAsked` and `Other` are failures
/// on bae's side, never a provider verdict: the first two are faults in bae's
/// code, which the client reports as bugs.
#[derive(Error)]
pub enum MusicBrainzError {
    /// MusicBrainz has nothing under the id asked for: a disc ID no release
    /// matches (404 or an empty result set), or a release, release group or
    /// artist it answers 404 for.
    #[error("MusicBrainz has nothing under {0}")]
    NotFound(String),
    /// The request never reached a response — connection refused, DNS
    /// failure, TLS, a dropped body. Prints every cause below reqwest's own
    /// text, which names none of them.
    #[error("MusicBrainz network error: {}", CauseChain(.0))]
    Network(#[source] reqwest::Error),
    /// The request could not be made: reqwest would not build it. Asking
    /// again fails the same way.
    #[error("MusicBrainz request could not be made: {}", CauseChain(.0))]
    Request(#[source] reqwest::Error),
    /// MusicBrainz redirected the request where bae does not follow: in a
    /// loop, or to no web address.
    #[error("MusicBrainz redirected the request where bae does not follow: {}", CauseChain(.0))]
    Redirected(#[source] reqwest::Error),
    /// The request timed out before a response arrived.
    #[error("MusicBrainz request timed out")]
    Timeout,
    /// MusicBrainz returned an HTTP error response. `status` is the HTTP
    /// status code when one was observed (`None` when reqwest classified
    /// a send error as carrying a status we couldn't read). `told_wait` is
    /// how long the response's `Retry-After` asked bae to wait before asking
    /// again, when it stated one.
    #[error("MusicBrainz returned an error response (status {status:?})")]
    Provider { status: Option<u16>, told_wait: Option<Duration> },
    /// A local failure reading an answer: JSON that does not parse, a
    /// search answer missing a field.
    #[error("MusicBrainz API error: {0}")]
    Other(String),
    /// MusicBrainz answered with an error of its own in place of the document
    /// asked for.
    #[error("MusicBrainz answered with an error: {0}")]
    ErrorAnswer(String),
    /// A search was asked for with nothing to search by, so no request was
    /// made.
    #[error("MusicBrainz was asked for nothing: {0}")]
    NothingAsked(&'static str),
    /// MusicBrainz turns everyone away, and the call gave way rather than
    /// wait: its caller asks another source. No caller outside the asking of
    /// the sources sees it.
    #[error("MusicBrainz is turning every client away")]
    TurnedAway,
}

impl std::fmt::Debug for MusicBrainzError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        bae_util::error_text::debug_as_text(f, "MusicBrainzError", self)
    }
}

impl TypedError for MusicBrainzError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            MusicBrainzError {
                NotFound,
                Network,
                Request,
                Redirected,
                Timeout,
                Provider,
                Other,
                ErrorAnswer,
                NothingAsked,
                TurnedAway
            }
        ));
        match self {
            Self::Network(error) | Self::Request(error) | Self::Redirected(error) => {
                fields.cause(error)
            }
            Self::NotFound(_)
            | Self::Timeout
            | Self::Provider { .. }
            | Self::Other(_)
            | Self::ErrorAnswer(_)
            | Self::NothingAsked(_)
            | Self::TurnedAway => {}
        }
    }
}

impl MusicBrainzError {
    /// Keep a request bae could not make apart from transport, timeout and
    /// HTTP status failures, each holding reqwest's error as its cause.
    fn from_reqwest(e: reqwest::Error) -> Self {
        match TransportFailure::of(&e) {
            TransportFailure::Unmakeable => MusicBrainzError::Request(e),
            TransportFailure::Redirected => MusicBrainzError::Redirected(e),
            TransportFailure::Timeout => MusicBrainzError::Timeout,
            TransportFailure::Status(status) => {
                MusicBrainzError::Provider { status: Some(status), told_wait: None }
            }
            TransportFailure::Network => MusicBrainzError::Network(e),
        }
    }
}

// ============================================================================
// Search
// ============================================================================

#[derive(Debug, Clone, Default)]
pub struct ReleaseSearchParams {
    pub artist: Option<String>,
    pub album: Option<String>,
    pub year: Option<String>,
    pub label: Option<String>,
    pub catalog_number: Option<String>,
    pub barcode: Option<String>,
}

impl ReleaseSearchParams {
    fn query_fields(&self) -> [(&Option<String>, &'static str, QueryValueFormat); 6] {
        [
            (&self.artist, "artist", QueryValueFormat::EveryWord),
            (&self.album, "release", QueryValueFormat::EveryWord),
            (&self.year, "date", QueryValueFormat::Bare),
            (&self.label, "label", QueryValueFormat::Quoted),
            (&self.catalog_number, "catno", QueryValueFormat::Quoted),
            (&self.barcode, "barcode", QueryValueFormat::Bare),
        ]
    }

    pub fn has_any_field(&self) -> bool {
        self.query_fields()
            .iter()
            .any(|(value, _, _)| value.as_deref().is_some_and(|value| !value.trim().is_empty()))
    }

    /// The filled fields as a Lucene query.
    fn build_query(&self) -> String {
        self.query_fields()
            .into_iter()
            .filter_map(|(value, key, format)| {
                let value = value.as_deref()?.trim();
                (!value.is_empty()).then(|| format.render(key, value))
            })
            .collect::<Vec<_>>()
            .join(" AND ")
    }
}

#[derive(Copy, Clone)]
enum QueryValueFormat {
    Bare,
    /// The value as one phrase.
    Quoted,
    /// Every word of the value required, in any order: a catalog may write a
    /// title's or an artist's words in another order than the folder does —
    /// "Album 1999" for "1999 Album", "Artist, The" for "The Artist". A word
    /// is what whitespace separates, kept whole, since MusicBrainz reads
    /// "1990-2000" as one word. Neither stop words nor words without a letter
    /// or a digit are asked for, unless the value has no other word:
    /// MusicBrainz's search requires a sign it is asked for, so asking for
    /// "&" leaves out a credit that joins two names with a comma.
    EveryWord,
}

impl QueryValueFormat {
    fn render(self, key: &str, value: &str) -> String {
        match self {
            Self::Bare => format!("{}:{}", key, value),
            Self::Quoted => format!("{}:{}", key, quoted(value)),
            Self::EveryWord => {
                let words: Vec<&str> = value.split_whitespace().collect();
                let asked: Vec<&str> = words
                    .iter()
                    .copied()
                    .filter(|word| !bae_types::text_match::is_stop_word(word))
                    .filter(|word| word.chars().any(char::is_alphanumeric))
                    .collect();
                let asked = if asked.is_empty() { words } else { asked };
                let required: Vec<String> =
                    asked.into_iter().map(|word| format!("+{}", quoted(word))).collect();
                format!("{}:({})", key, required.join(" "))
            }
        }
    }
}

/// `value` as one Lucene phrase.
fn quoted(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

impl MusicBrainz {
    /// MusicBrainz's own web service.
    pub fn new(http: Http, diagnostics: Diagnostics) -> Self {
        let clock = http.clock().clone();
        let limiter = RateLimiter::counted(REQUEST_INTERVAL, RATE_WINDOW, clock);
        Self::with_limiter(http, OFFICIAL_BASE_URL.to_string(), limiter, diagnostics)
    }

    /// Our mirror of MusicBrainz at `address`, which answers MusicBrainz's
    /// paths under `ws/2/` and has no wait between requests.
    pub fn mirror(http: Http, address: &str, diagnostics: Diagnostics) -> Self {
        let clock = http.clock().clone();
        let limiter = RateLimiter::counted(Duration::ZERO, RATE_WINDOW, clock);
        Self::with_limiter(http, format!("{address}/ws/2"), limiter, diagnostics)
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
        Self::with_limiter(http, format!("{address}/ws/2"), limiter, Diagnostics::noop())
    }

    /// The requests waiting in `priority`'s queue once at least `count` are,
    /// oldest first.
    #[cfg(any(test, feature = "test-instrumentation"))]
    pub async fn queued_requests_reaching(
        &self,
        priority: crate::rate_limiter::CallPriority,
        count: usize,
    ) -> Vec<u64> {
        self.limiter.queued_tickets_reaching(priority, count).await
    }

    /// Every request that waited for its slot, in the order admitted.
    #[cfg(any(test, feature = "test-instrumentation"))]
    pub fn admitted_requests(&self) -> Vec<(crate::rate_limiter::CallPriority, u64)> {
        self.limiter.admitted_tickets()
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
            responses: SessionCache::new("MusicBrainz response cache", PROVIDER_RESPONSE_CAPACITY),
            asking: KeyedTurns::new("MusicBrainz requests"),
            diagnostics,
        }
    }

    /// One web-service URL. `path` is everything after `ws/2/`, query string
    /// included.
    fn ws2(&self, path: &str) -> String {
        format!("{}/{path}", self.base_url)
    }

    /// Where a release's own document is fetched from. Named once, because the
    /// response cache is keyed by URL: the request and anything putting an answer
    /// where the request will look for it have to agree on it.
    fn release_url(&self, release_id: &str) -> String {
        self.ws2(&format!(
            "release/{release_id}?inc=recordings+artist-credits+release-groups+release-group-rels+url-rels+labels+media+discids+recording-level-rels+work-level-rels+work-rels+artist-rels+annotation"
        ))
    }

    fn release_group_url(&self, release_group_id: &str) -> String {
        self.ws2(&format!("release-group/{release_group_id}?inc=artist-credits+url-rels&fmt=json"))
    }

    /// Where a Disc ID's releases are looked up. The endpoint takes these
    /// includes and refuses `annotation`, `discids`, `media` and the recording-
    /// and work-level relations. `artist-rels` is asked for, so a release read
    /// from the answer states the artists it credits as roles, which the draft of
    /// an unattended pick is read from. Every release in its answer lists all its
    /// media, each with its tracks and the Disc IDs registered against it,
    /// whatever is asked. Its releases lack the annotation and the recording- and
    /// work-level relations the release lookup states. Neither endpoint states a
    /// release group's own links, `release-group-rels` included: those are on the
    /// group's page.
    fn discid_url(&self, discid: &str) -> String {
        self.ws2(&format!(
            "discid/{discid}?inc=recordings+artist-credits+release-groups+url-rels+labels+artist-rels"
        ))
    }

    /// MusicBrainz's URL documents for `pages`, as [`asked_pages`] orders them,
    /// including the relationships each needs. Query encoding preserves each
    /// complete address.
    fn discogs_lookup_url(&self, pages: &[DiscogsPage]) -> String {
        let mut include: Vec<&str> = pages.iter().map(DiscogsPage::include).collect();
        include.sort();
        include.dedup();
        let mut url = reqwest::Url::parse(&self.ws2("url")).expect("MusicBrainz base URL is valid");
        {
            let mut query = url.query_pairs_mut();
            for page in pages {
                query.append_pair("resource", &page.resource());
            }
            // A space is encoded as the `+` MusicBrainz separates includes with.
            query.append_pair("inc", &include.join(" ")).append_pair("fmt", "json");
        }
        url.to_string()
    }

    /// The refusal of a call that names nothing to search by, which makes no
    /// request. Callers ask only with something to search by, so this is a
    /// fault in bae's code, reported as a bug under `operation`.
    fn nothing_asked(&self, operation: &'static str, why: &'static str) -> MusicBrainzError {
        let error = MusicBrainzError::NothingAsked(why);
        self.diagnostics.report_bug(operation, &error);
        error
    }

    /// Admit the calls of `works` ahead of every other, and no other work's.
    pub(crate) fn await_work(&self, works: &std::collections::BTreeSet<CallWork>) {
        self.limiter.set_awaited_work(works);
    }

    /// One MusicBrainz GET, answered as [`Self::get_request`] answers it.
    async fn get(&self, url: &str, class: CallClass) -> Result<String, MusicBrainzError> {
        self.get_request(self.http.get(url), class).await
    }

    /// `request`'s answer, from the cache when this URL already has one —
    /// without waiting for a rate-limit slot — and otherwise sent, once for
    /// the callers of `class` asking at the same time. A response is
    /// kept when its status is stable, unless it holds MusicBrainz's error. The
    /// body is the whole response; each caller parses what it needs out of it.
    async fn get_request(
        &self,
        request: reqwest::RequestBuilder,
        class: CallClass,
    ) -> Result<String, MusicBrainzError> {
        self.answer(request, class, Keeping::Kept).await
    }

    /// [`Self::get`], with the answer not kept: a page of an artist's lists,
    /// which the library stores, and which a later read asks again for what
    /// the catalog lists then.
    async fn get_unkept(&self, url: &str, class: CallClass) -> Result<String, MusicBrainzError> {
        self.answer(self.http.get(url), class, Keeping::Unkept).await
    }

    /// `request`'s answer, from the cache when this URL already has one, and
    /// otherwise sent, once for the callers of `class` asking at the same
    /// time, and kept as `keeping` says.
    async fn answer(
        &self,
        request: reqwest::RequestBuilder,
        class: CallClass,
        keeping: Keeping,
    ) -> Result<String, MusicBrainzError> {
        let request = request
            .header("Accept", "application/json")
            .build()
            .map_err(MusicBrainzError::from_reqwest)?;
        let key = request.url().to_string();

        let _turn = self.asking.take((key.clone(), class)).await;
        if let Some(cached) = self.responses.get_cloned(&key) {
            debug!("MusicBrainz response cache hit for {}", key);
            return mb_body(cached, None);
        }

        let response = self.send(request, class).await?;
        let status = response.status().as_u16();
        let told_wait = bae_util::http::told_wait(response.headers(), self.http.clock().now());
        let body = response.text().await.map_err(MusicBrainzError::from_reqwest)?;
        let response = CachedResponse { status, body };

        if !response.is_success() {
            warn!("MusicBrainz API error response ({} from {}): {}", status, key, response.body);
        }
        let answer = mb_body(response.clone(), told_wait).and_then(without_error_document);
        if keeping == Keeping::Kept
            && is_cacheable(status)
            && !matches!(answer, Err(MusicBrainzError::ErrorAnswer(_)))
        {
            self.responses.put(key, response);
        }
        answer
    }

    /// Return once MusicBrainz keeps a call of `work` waiting by turning
    /// everyone away, with `waiting`, or once it no longer does, without.
    pub(crate) async fn held_up(&self, work: CallWork, waiting: bool) {
        self.limiter.held_up(work, waiting).await;
    }

    /// Send `request` once the limiter admits it, handing the limiter what the
    /// response says of MusicBrainz's rate. A 503 from MusicBrainz's rate
    /// limiter is its rate, not its answer: the limiter holds every request
    /// until the refusing window starts over, or longer and longer while the
    /// servers turn everyone away, and this one is sent again then, however
    /// often that takes — so a rate limit never reaches a caller as a failed
    /// lookup, and only dropping the future ends the wait. A call that gives
    /// way ([`CallClass::giving_way`]) is instead given back as
    /// [`MusicBrainzError::TurnedAway`] while the servers turn everyone away.
    async fn send(
        &self,
        request: reqwest::Request,
        class: CallClass,
    ) -> Result<reqwest::Response, MusicBrainzError> {
        loop {
            let attempt = request.try_clone().expect("a MusicBrainz request has no streamed body");
            let Some(admitted) = self.limiter.admission(class).await else {
                return Err(MusicBrainzError::TurnedAway);
            };
            let response =
                self.http.execute(attempt).await.map_err(MusicBrainzError::from_reqwest)?;
            let rate =
                mb_rate_answer(response.status(), response.headers(), self.http.clock().now());
            let zone = || {
                response
                    .headers()
                    .get(RATE_ZONE)
                    .and_then(|zone| zone.to_str().ok())
                    .unwrap_or_default()
            };
            match admitted.answered(rate) {
                Some(RowChange::Began { hold }) => warn!(
                    "MusicBrainz is turning every client away ({}); asking less and less often \
                     until it answers, first in {hold:?}",
                    zone()
                ),
                Some(RowChange::Ended { refusals, lasted }) => warn!(
                    "MusicBrainz answered again, after turning away {refusals} request(s) in a \
                     row over {lasted:?}"
                ),
                // Reported as the call that finds it begins.
                Some(RowChange::Abandoned { .. }) | None => {}
            }
            match rate {
                RateAnswer::Refused { wait } => warn!(
                    "MusicBrainz turned a request away for its rate ({}); holding every \
                     MusicBrainz request {} before sending it again",
                    zone(),
                    wait.map_or_else(|| format!("{RATE_WINDOW:?}"), |wait| format!("{wait:?}"))
                ),
                // Logged as its row begins and ends.
                RateAnswer::Overloaded { .. } => {
                    if class.gives_way() {
                        return Err(MusicBrainzError::TurnedAway);
                    }
                }
                RateAnswer::Counted(_) | RateAnswer::Silent | RateAnswer::Failing => {
                    return Ok(response)
                }
            }
        }
    }

    /// The releases MusicBrainz registers a Disc ID against, each parsed and
    /// as its own document in the answer: the release lookup's document less
    /// the annotation and the relations, which the release lookup adds. The
    /// endpoint can't include the annotation or the recording- and work-level
    /// relations; bae doesn't ask it for the artist relations it could give.
    pub async fn lookup_by_discid(
        &self,
        discid: &str,
        class: CallClass,
    ) -> Result<Vec<(MbReleaseResponse, String)>, MusicBrainzError> {
        self.retried("MusicBrainz DiscID lookup", class, || {
            self.lookup_by_discid_once(discid, class)
        })
        .await
    }

    async fn lookup_by_discid_once(
        &self,
        discid: &str,
        class: CallClass,
    ) -> Result<Vec<(MbReleaseResponse, String)>, MusicBrainzError> {
        debug!("MusicBrainz: Looking up DiscID '{}'", discid);
        let url = self.discid_url(discid);
        debug!("MusicBrainz API request: {}", url);

        let body = match self.get(&url, class).await {
            Ok(body) => body,
            Err(MusicBrainzError::Provider { status: Some(404), .. }) => {
                return Err(MusicBrainzError::NotFound(discid.to_string()));
            }
            Err(error) => return Err(error),
        };

        let disc_response: DiscIdResponse = serde_json::from_str(&body)
            .map_err(|e| MusicBrainzError::Other(format!("Failed to parse JSON: {}", e)))?;

        if disc_response.releases.is_empty() {
            return Err(MusicBrainzError::NotFound(discid.to_string()));
        }

        let releases = disc_response
            .releases
            .into_iter()
            .map(|raw| {
                let release: MbReleaseResponse = serde_json::from_str(raw.get()).map_err(|e| {
                    MusicBrainzError::Other(format!("Failed to parse a Disc ID release: {e}"))
                })?;
                Ok((release, raw.get().to_owned()))
            })
            .collect::<Result<Vec<_>, MusicBrainzError>>()?;

        debug!("MusicBrainz found {} release(s) for DiscID {}", releases.len(), discid);

        Ok(releases)
    }

    /// Look up only the requested release, returning its parsed and raw document.
    /// Its parent and linked documents are fetched independently by the caller.
    pub async fn lookup_release_by_id(
        &self,
        release_id: &str,
        class: CallClass,
    ) -> Result<(MbReleaseResponse, String), MusicBrainzError> {
        self.retried("MusicBrainz release fetch", class, || async {
            let raw_json = match self.get(&self.release_url(release_id), class).await {
                Ok(body) => body,
                Err(MusicBrainzError::Provider { status: Some(404), .. }) => {
                    return Err(MusicBrainzError::NotFound(release_id.to_string()));
                }
                Err(error) => return Err(error),
            };
            let response: MbReleaseResponse = serde_json::from_str(&raw_json).map_err(|error| {
                MusicBrainzError::Other(format!("Failed to parse release JSON: {error}"))
            })?;
            Ok((response, raw_json))
        })
        .await
    }

    /// A release-group's raw JSON, for archival.
    pub async fn fetch_release_group_json(
        &self,
        release_group_id: &str,
        class: CallClass,
    ) -> Result<String, MusicBrainzError> {
        let url = self.release_group_url(release_group_id);
        debug!("Fetching release-group JSON: {}", url);

        self.retried("MusicBrainz release-group fetch", class, || async {
            let json = match self.get(&url, class).await {
                Ok(body) => body,
                Err(MusicBrainzError::Provider { status: Some(404), .. }) => {
                    return Err(MusicBrainzError::NotFound(release_group_id.to_string()));
                }
                Err(error) => return Err(error),
            };
            parse_release_group(&json).map_err(|error| {
                MusicBrainzError::Other(format!("Failed to parse release-group JSON: {error}"))
            })?;
            Ok(json)
        })
        .await
    }

    /// The MusicBrainz ids each of `pages` is linked from — the releases that
    /// link a Discogs release's page as themselves, the release groups that
    /// link a master's as their album — asked in one request. A page whose
    /// address MusicBrainz has no document for is left out of the answer, as
    /// MusicBrainz leaves it out of its own; a known page linked from nothing
    /// answers no ids.
    pub async fn lookup_discogs_pages(
        &self,
        pages: &[DiscogsPage],
        class: CallClass,
    ) -> Result<HashMap<DiscogsPage, Vec<String>>, MusicBrainzError> {
        let pages = asked_pages(pages);
        let url = self.discogs_lookup_url(&pages);
        self.retried("MusicBrainz URL lookup", class, || async {
            let body = match self.get(&url, class).await {
                Ok(body) => body,
                // The URL endpoint answers one address it has no document
                // for with a 404.
                Err(MusicBrainzError::Provider { status: Some(404), .. }) => {
                    return Ok(HashMap::new())
                }
                Err(error) => return Err(error),
            };
            parse_discogs_lookup(&pages, &body).map_err(|error| {
                MusicBrainzError::Other(format!("Failed to parse URL lookup JSON: {error}"))
            })
        })
        .await
    }

    /// Every recording registered under any of `isrcs`, each with the
    /// releases it is on: one search for all of them, asked a page at a time
    /// until every match is in. A search matches loosely, so the caller keeps
    /// only the recordings registered under a code it asked for.
    pub async fn search_recordings_by_isrcs(
        &self,
        isrcs: &[String],
        class: CallClass,
    ) -> Result<Vec<SearchRecording>, MusicBrainzError> {
        // Outside the retry: no request is made, so repeating cannot help.
        if isrcs.is_empty() {
            return Err(self.nothing_asked(
                "MusicBrainz ISRC search",
                "An ISRC search needs at least one code",
            ));
        }
        let query = format!("isrc:({})", isrcs.join(" OR "));
        let mut recordings = Vec::new();
        loop {
            let offset = recordings.len();
            let page = self
                .retried("MusicBrainz ISRC search", class, || {
                    self.search_recordings_once(&query, offset, class)
                })
                .await?;
            let total = page.count;
            let answered = page.recordings.len();
            recordings.extend(page.recordings);
            if answered == 0 || recordings.len() >= total {
                return Ok(recordings);
            }
        }
    }

    async fn search_recordings_once(
        &self,
        query: &str,
        offset: usize,
        class: CallClass,
    ) -> Result<RecordingSearchResponse, MusicBrainzError> {
        let offset = offset.to_string();
        let limit = RECORDING_SEARCH_PAGE.to_string();
        let request = self.http.get(&self.ws2("recording")).query(&[
            ("query", query),
            ("limit", limit.as_str()),
            ("offset", offset.as_str()),
        ]);
        let body = match self.get_request(request, class).await {
            Ok(body) => body,
            Err(MusicBrainzError::Provider { status: Some(404), .. }) => {
                return Ok(RecordingSearchResponse { count: 0, recordings: Vec::new() })
            }
            Err(error) => return Err(error),
        };
        serde_json::from_str(&body).map_err(|error| {
            MusicBrainzError::Other(format!("Failed to parse recording search JSON: {error}"))
        })
    }

    pub async fn search_releases_with_params(
        &self,
        params: &ReleaseSearchParams,
        class: CallClass,
    ) -> Result<Vec<SearchRelease>, MusicBrainzError> {
        // Outside the retry: no request is made, so repeating cannot help.
        if !params.has_any_field() {
            return Err(self.nothing_asked(
                "MusicBrainz search",
                "At least one search field must be provided",
            ));
        }
        self.retried("MusicBrainz search", class, || {
            self.search_releases_with_params_once(params, class)
        })
        .await
    }

    async fn search_releases_with_params_once(
        &self,
        params: &ReleaseSearchParams,
        class: CallClass,
    ) -> Result<Vec<SearchRelease>, MusicBrainzError> {
        let query = params.build_query();
        debug!("MusicBrainz: Searching with params: {:?}", params);
        debug!("   Query: {}", query);
        let url = self.ws2("release");
        debug!("MusicBrainz API request: {}?query={}&limit=25", url, query);

        let request = self.http.get(&url).query(&[("query", query.as_str()), ("limit", "25")]);
        let body = match self.get_request(request, class).await {
            Ok(body) => body,
            Err(MusicBrainzError::Provider { status: Some(404), .. }) => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };

        let search_response: SearchResponse = serde_json::from_str(&body)
            .map_err(|e| MusicBrainzError::Other(format!("Failed to parse JSON: {}", e)))?;
        let releases = search_response.releases;

        debug!("Found {} release(s)", releases.len());
        Ok(releases)
    }

    /// Put `body` where a request built right now for `url` would look for it.
    #[cfg(any(test, feature = "test-utils"))]
    fn seed_response(&self, url: &str, status: u16, body: String) {
        self.responses.put(bae_util::http::response_key(url), CachedResponse { status, body });
    }

    /// Put MusicBrainz's answer to asking about these Discogs pages together
    /// where that request will look for it, so a test can drive the lookup by
    /// Discogs address without the network. Each page comes with the
    /// MusicBrainz id linking it, or `None` for an address MusicBrainz has no
    /// document for — the natural answer for a synthetic test release.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn seed_discogs_page_lookup(&self, answers: &[(DiscogsPage, Option<&str>)]) {
        let pages: Vec<DiscogsPage> = answers.iter().map(|(page, _)| page.clone()).collect();
        let pages = asked_pages(&pages);
        assert_eq!(pages.len(), answers.len(), "each page is answered once");
        let linked = |page: &DiscogsPage| {
            answers.iter().find(|(answered, _)| answered == page).and_then(|(_, id)| *id)
        };
        let document = |page: &DiscogsPage| {
            let id = linked(page)?;
            Some(serde_json::json!({
                "resource": page.resource(),
                "relations": [page.relation_json(id)],
            }))
        };
        let url = self.discogs_lookup_url(&pages);
        match pages.as_slice() {
            [page] => match document(page) {
                Some(document) => self.seed_response(&url, 200, document.to_string()),
                None => self.seed_response(&url, 404, String::new()),
            },
            _ => {
                let urls: Vec<_> = pages.iter().filter_map(document).collect();
                self.seed_response(
                    &url,
                    200,
                    serde_json::json!({
                        "url-count": urls.len(), "url-offset": 0, "urls": urls,
                    })
                    .to_string(),
                );
            }
        }
    }

    /// Pre-populate a release document, so a test can drive release lookup without
    /// an HTTP call. `raw_json` is the endpoint's own answer: it is what gets
    /// archived, what a later projection replays from, and what the client parses
    /// here, so those three cannot disagree.
    ///
    /// Each artist the release names that no answer is seeded for is an
    /// artist MusicBrainz does not have, so a write that looks up the people
    /// the release credits learns nothing of them instead of failing on the
    /// test transport.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn seed_release_cache(&self, release_id: &str, raw_json: String) {
        crate::test_releases::seed_named_artists_absent(
            &self.responses,
            &raw_json,
            &["artist"],
            |artist_id| self.artist_url(artist_id),
        );
        self.seed_response(&self.release_url(release_id), 200, raw_json);
    }

    /// Pre-populate the answer for `artist_id` as an artist MusicBrainz does
    /// not have (404), which the person's sources read as nothing to give.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn seed_artist_absent(&self, artist_id: &str) {
        self.seed_response(&self.artist_url(artist_id), 404, String::new());
    }

    /// Pre-populate a release-group document. Pairs with `seed_release_cache`.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn seed_release_group_json_cache(&self, release_group_id: &str, raw_json: String) {
        self.seed_response(&self.release_group_url(release_group_id), 200, raw_json);
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
