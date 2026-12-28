//! Shared outbound HTTP client configuration.

use reqwest::redirect::Policy;
use std::time::{Duration, SystemTime};

/// User-agent sent on every bae-originated HTTP request (MusicBrainz, Discogs,
/// the Cover Art Archive, artist images). Some APIs reject requests without a
/// descriptive agent, so keep it identifying.
pub const USER_AGENT: &str = "bae/1.0 +https://github.com/bae-fm/bae";

/// Total ceiling on one request bae sends to a provider, the whole body read
/// included.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// Bounded time to establish a TCP + TLS connection to any provider.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// Stall guard for any provider socket after the request starts.
const READ_TIMEOUT: Duration = Duration::from_secs(30);

/// Maximum redirects any provider request may follow.
const MAX_REDIRECTS: usize = 10;

/// Ceiling for image/cover bodies read into memory.
pub const MAX_IMAGE_BYTES: usize = 32 * 1024 * 1024;

/// How long a response asks its client to wait before asking again, read off
/// its `Retry-After`: a number of seconds, or an HTTP-date. A date is measured
/// from the response's own `Date` — the server's clock, so this machine's
/// being off does not stretch or cut the wait — and from `now`, the
/// transport's clock as the response came back, only when the response states
/// no date. `None` when the response has no `Retry-After` or one that says
/// nothing readable; a date already past asks for no wait.
///
/// The one reader of the header: every provider client hands the retry loop
/// what this returns.
pub fn told_wait(headers: &reqwest::header::HeaderMap, now: SystemTime) -> Option<Duration> {
    let retry_after = headers.get(reqwest::header::RETRY_AFTER)?.to_str().ok()?;
    let date = headers.get(reqwest::header::DATE).and_then(|value| value.to_str().ok());
    told_wait_at(retry_after, date, now.into())
}

/// How long until the instant a response names in `header`, as whole seconds
/// since the Unix epoch. Measured from the response's own `Date`, as
/// [`told_wait`] measures a date — from `now` only when the response states
/// no date. `Date` is whole seconds too, so the wait can run up to a second
/// past the instant, never short of it. `None` when the response has no such
/// header or one that says nothing readable; an instant already past asks for
/// no wait.
pub fn wait_until_epoch(
    headers: &reqwest::header::HeaderMap,
    header: &str,
    now: SystemTime,
) -> Option<Duration> {
    let epoch = headers.get(header)?.to_str().ok()?.trim().parse::<i64>().ok()?;
    let date = headers.get(reqwest::header::DATE).and_then(|value| value.to_str().ok());
    wait_until_epoch_at(epoch, date, now.into())
}

fn wait_until_epoch_at(epoch: i64, date: Option<&str>, now: time::UtcDateTime) -> Option<Duration> {
    let until = time::UtcDateTime::from_unix_timestamp(epoch).ok()?;
    let from = date.and_then(http_date).unwrap_or(now);
    Some(Duration::try_from(until - from).unwrap_or(Duration::ZERO))
}

fn told_wait_at(retry_after: &str, date: Option<&str>, now: time::UtcDateTime) -> Option<Duration> {
    let retry_after = retry_after.trim();
    if let Ok(seconds) = retry_after.parse::<u64>() {
        return Some(Duration::from_secs(seconds));
    }
    let until = http_date(retry_after)?;
    let from = date.and_then(http_date).unwrap_or(now);
    Some(Duration::try_from(until - from).unwrap_or(Duration::ZERO))
}

/// An HTTP-date in its preferred form, `Sun, 06 Nov 1994 08:49:37 GMT`, which
/// is an RFC 2822 date.
fn http_date(value: &str) -> Option<time::UtcDateTime> {
    time::OffsetDateTime::parse(value.trim(), &time::format_description::well_known::Rfc2822)
        .ok()
        .map(time::OffsetDateTime::to_utc)
}

/// One provider response worth keeping: the status it came back with and the
/// whole body. The MusicBrainz and Discogs clients hold these keyed by request
/// URL, so asking a provider the same question twice in one session costs one
/// round trip.
#[derive(Clone)]
pub struct CachedResponse {
    pub status: u16,
    pub body: String,
}

impl CachedResponse {
    pub fn is_success(&self) -> bool {
        is_success(self.status)
    }

    /// The body on a success, and the status otherwise.
    pub fn into_body(self) -> Result<String, u16> {
        if self.is_success() {
            Ok(self.body)
        } else {
            Err(self.status)
        }
    }
}

fn is_success(status: u16) -> bool {
    (200..300).contains(&status)
}

/// Whether a status is the provider's answer rather than its momentary state. A
/// 2xx and a 404 are stable — asking again returns the same thing. A 429, a 5xx
/// and every transport failure say only that this attempt did not land, so the
/// next caller asks again. A 401 answers a question about the key in the
/// request's own headers, which no URL names, so it is not this URL's answer
/// either.
pub fn is_cacheable(status: u16) -> bool {
    is_success(status) || status == 404
}

/// A response's cache key: the request URL as reqwest renders it. A test puts a
/// canned answer at this key and the request that looks for it computes the
/// same one, so the two cannot drift apart over URL normalization.
#[cfg(any(test, feature = "test-utils"))]
pub fn response_key(url: &str) -> String {
    reqwest::Url::parse(url).expect("a provider request URL parses").to_string()
}

/// A `reqwest` client builder pre-set with bae's outbound HTTP policy: its
/// user agent, its redirect policy, and the time it gives a connection and
/// each read. Callers add their endpoint's settings and call `.build()`
/// themselves, so each keeps its own error handling.
pub fn client_builder() -> reqwest::ClientBuilder {
    untimed_client_builder().connect_timeout(CONNECT_TIMEOUT).read_timeout(READ_TIMEOUT)
}

/// bae's user agent and redirect policy, with no timeout of any kind.
fn untimed_client_builder() -> reqwest::ClientBuilder {
    reqwest::Client::builder().user_agent(USER_AGENT).redirect(redirect_policy())
}

/// Follow at most [`MAX_REDIRECTS`] redirects, and only to web addresses.
/// reqwest reports a redirect to another scheme as a request it could not
/// build, which reads as bae's own fault, so the policy refuses it first, as a
/// redirect.
fn redirect_policy() -> Policy {
    Policy::custom(|attempt| {
        if attempt.previous().len() > MAX_REDIRECTS {
            attempt.error("too many redirects")
        } else if !matches!(attempt.url().scheme(), "http" | "https") {
            attempt.error("a redirect to an address that is not a web address")
        } else {
            attempt.follow()
        }
    })
}

/// How bae's outbound requests reach the network: one client with bae's user
/// agent, timeouts and redirect policy, whose connection pool every provider
/// shares, and the clock the time between requests passes on — the spacing a
/// provider's rate asks for, and the wait before a failed request is asked
/// again. Built once when the app starts and handed to each provider.
///
/// The transport alone times its requests: [`Self::new`] gives each one
/// `CONNECT_TIMEOUT` to connect, `READ_TIMEOUT` for each read and
/// `REQUEST_TIMEOUT` in all, and a request built from [`Self::get`] carries
/// no timeout of its own.
///
/// Requests are always built against the real addresses. A test builds one
/// whose requests go to local servers instead — `Http::for_test` sends every
/// host to a port nothing listens on, and `Http::serve` routes a host to a
/// fake — so a test never reaches the network unless it sends its hosts as
/// addressed (`Http::send_unrouted_as_addressed`), and the URLs a response
/// is cached under, or a cover is stored under, are the ones production uses.
/// A test transport times nothing: a request ends when its local server
/// answers, closes or refuses it, so a test that holds one decides alone how
/// long it waits, and no wall-clock time the test takes can end it.
#[derive(Clone)]
pub struct Http {
    client: reqwest::Client,
    clock: coven::ClockRef,
    #[cfg(any(test, feature = "test-utils"))]
    routes: Option<std::sync::Arc<TestRoutes>>,
}

/// Where a test's requests go, by host: a host with a route goes to its
/// origin, and every other host as `unrouted` says.
#[cfg(any(test, feature = "test-utils"))]
#[derive(Clone)]
struct TestRoutes {
    by_host: std::collections::HashMap<String, reqwest::Url>,
    unrouted: Unrouted,
}

/// Where a test transport sends a host no route names.
#[cfg(any(test, feature = "test-utils"))]
#[derive(Clone)]
enum Unrouted {
    /// Nowhere: the request fails as a request to a host that does not exist,
    /// sent by this client, which fails every name lookup, so the request
    /// fails with a transport error and never opens a socket.
    Refused(reqwest::Client),
    /// To this origin.
    To(reqwest::Url),
    /// Where the request's own URL says, as a production transport sends it.
    AsAddressed,
}

impl Http {
    /// A transport whose waits between requests pass on `clock`.
    pub fn new(clock: coven::ClockRef) -> Result<Self, reqwest::Error> {
        Ok(Self {
            client: client_builder().timeout(REQUEST_TIMEOUT).build()?,
            clock,
            #[cfg(any(test, feature = "test-utils"))]
            routes: None,
        })
    }

    /// A transport whose every request fails with a transport error, at once
    /// and without opening a socket, until [`Self::serve`] routes its host. It
    /// puts no timeout on a request. Its waits between requests pass as they
    /// are armed, on a clock of its own; [`Self::on_clock`] puts them on one
    /// the test reads or moves.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn for_test() -> Self {
        let fixed = std::sync::Arc::new(coven::FixedClock::new(std::time::UNIX_EPOCH));
        Self {
            client: untimed_client_builder().build().expect("the test HTTP client builds"),
            clock: std::sync::Arc::new(coven::PollingClock::new(fixed)),
            routes: Some(std::sync::Arc::new(TestRoutes {
                by_host: std::collections::HashMap::new(),
                unrouted: Unrouted::Refused(refusing_client()),
            })),
        }
    }

    /// This test transport with its waits between requests on `clock`.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn on_clock(mut self, clock: coven::ClockRef) -> Self {
        assert!(self.routes.is_some(), "only a test transport changes its clock");
        self.clock = clock;
        self
    }

    /// The clock the waits between requests pass on.
    pub fn clock(&self) -> &coven::ClockRef {
        &self.clock
    }

    /// This transport with requests for `host` sent to `origin`, a local
    /// server's scheme, host and port.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn serve(mut self, host: &str, origin: &str) -> Self {
        self.test_routes_mut()
            .by_host
            .insert(host.to_string(), reqwest::Url::parse(origin).expect("a test origin parses"));
        self
    }

    /// This test transport sends hosts without a route to `origin`.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn serve_every_host(mut self, origin: reqwest::Url) -> Self {
        self.test_routes_mut().unrouted = Unrouted::To(origin);
        self
    }

    /// This transport with every host not routed on its own sent where its
    /// URL says: for a test whose local servers are named by their own
    /// addresses, or one that needs the system resolver's answer for a host.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn send_unrouted_as_addressed(mut self) -> Self {
        self.test_routes_mut().unrouted = Unrouted::AsAddressed;
        self
    }

    #[cfg(any(test, feature = "test-utils"))]
    fn test_routes_mut(&mut self) -> &mut TestRoutes {
        std::sync::Arc::make_mut(self.routes.as_mut().expect("only a test transport routes hosts"))
    }

    pub fn get(&self, url: &str) -> reqwest::RequestBuilder {
        self.client.get(url)
    }

    /// Send `request`. The URL it was built with is the one it is known by;
    /// only where it is sent changes on a transport that routes hosts.
    pub async fn execute(&self, request: reqwest::Request) -> reqwest::Result<reqwest::Response> {
        #[cfg(any(test, feature = "test-utils"))]
        let (client, request) = match self.routed(request) {
            Routed::To(request) => (self.client.clone(), request),
            Routed::Refused(client, request) => (client, request),
        };
        #[cfg(not(any(test, feature = "test-utils")))]
        let client = self.client.clone();
        client.execute(request).await
    }

    /// Route a test request according to the transport's routes. A timeout
    /// on the request fails the test because the transport sets the timeout
    /// policy. A production transport keeps the request's destination.
    #[cfg(any(test, feature = "test-utils"))]
    fn routed(&self, mut request: reqwest::Request) -> Routed {
        let Some(routes) = &self.routes else {
            return Routed::To(request);
        };
        assert!(
            request.timeout().is_none(),
            "a request to {} carries its own timeout; only the transport times a request",
            request.url()
        );
        let routed = request.url().host_str().and_then(|host| routes.by_host.get(host));
        let origin = match (routed, &routes.unrouted) {
            (Some(origin), _) | (None, Unrouted::To(origin)) => origin.clone(),
            (None, Unrouted::AsAddressed) => return Routed::To(request),
            (None, Unrouted::Refused(client)) => {
                // An address names no host to look up, so the request names
                // one that does not exist.
                if request.url().domain().is_none() {
                    request
                        .url_mut()
                        .set_host(Some(UNREACHABLE_HOST))
                        .expect("a test host name applies");
                }
                return Routed::Refused(client.clone(), request);
            }
        };
        let url = request.url_mut();
        url.set_scheme(origin.scheme()).expect("a test origin's scheme applies");
        url.set_host(origin.host_str()).expect("a test origin's host applies");
        url.set_port(origin.port()).expect("a test origin's port applies");
        Routed::To(request)
    }
}

/// Where a transport that routes hosts sends a request.
#[cfg(any(test, feature = "test-utils"))]
enum Routed {
    /// On the client, to the URL the request now carries.
    To(reqwest::Request),
    /// On the refusing client, which fails it at the name lookup.
    Refused(reqwest::Client, reqwest::Request),
}

/// The host name a request to an address takes when a test transport refuses
/// it: `.invalid` never resolves.
#[cfg(any(test, feature = "test-utils"))]
const UNREACHABLE_HOST: &str = "bae-test.invalid";

/// A client whose every name lookup fails, so a request that names a host fails
/// as a connection that never opened: no socket, no wait, on every platform.
/// A refused connection to a port nothing listens on costs seconds on Windows,
/// which retries before it reports the refusal.
#[cfg(any(test, feature = "test-utils"))]
fn refusing_client() -> reqwest::Client {
    struct NoHost;
    impl reqwest::dns::Resolve for NoHost {
        fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
            let refusal: Box<dyn std::error::Error + Send + Sync> =
                format!("no such host: {}", name.as_str()).into();
            Box::pin(std::future::ready(Err(refusal)))
        }
    }
    untimed_client_builder()
        .dns_resolver(std::sync::Arc::new(NoHost))
        .build()
        .expect("the refusing test client builds")
}

/// The origin of a local server that answers every request 404: a host with
/// nothing at any address a test reaches. It runs on the calling test's
/// runtime and ends with it.
#[cfg(any(test, feature = "test-utils"))]
pub async fn serve_not_found() -> String {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener =
        tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("the not-found server binds");
    let origin =
        format!("http://{}", listener.local_addr().expect("the not-found server has an address"));
    #[expect(clippy::disallowed_methods, reason = "test support: the server ends with its test")]
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            tokio::spawn(async move {
                // Read the whole request head before answering, so the client
                // is not answered mid-send.
                let mut head = Vec::new();
                let mut chunk = [0u8; 1024];
                while !head.windows(4).any(|window| window == b"\r\n\r\n") {
                    let read = stream
                        .read(&mut chunk)
                        .await
                        .expect("the not-found server reads a request");
                    assert!(read > 0, "the client closed before sending a request");
                    head.extend_from_slice(&chunk[..read]);
                }
                stream
                    .write_all(
                        b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                    )
                    .await
                    .expect("the not-found server answers");
            });
        }
    });
    origin
}

/// The error reqwest returns for a request to a port nothing listens on: a
/// transport failure with a real cause chain, for a test that needs one.
#[cfg(any(test, feature = "test-utils"))]
pub async fn refused_request_error() -> reqwest::Error {
    client_builder()
        .build()
        .expect("the test HTTP client builds")
        .get("http://127.0.0.1:1/")
        .send()
        .await
        .expect_err("nothing listens on port 1")
}

/// The error reqwest returns for a request it will not build.
#[cfg(any(test, feature = "test-utils"))]
pub fn unbuildable_request_error() -> reqwest::Error {
    reqwest::Client::new().get("not a URL").build().expect_err("a relative URL does not build")
}

/// What a request that got no usable answer failed as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportFailure {
    /// The request could not be made: reqwest would not build it, such as
    /// from a URL that does not parse. Asking again fails the same way.
    Unmakeable,
    /// The host redirected the request in a loop, more times than bae
    /// follows, or to no web address, so no answer arrived. Asking again fails
    /// the same way.
    Redirected,
    /// The request timed out before a response arrived.
    Timeout,
    /// The error carries an HTTP status.
    Status(u16),
    /// No response arrived: connection, DNS, TLS, a dropped body.
    Network,
}

impl TransportFailure {
    /// How `error`, from a build, a send or a body read, failed.
    pub fn of(error: &reqwest::Error) -> Self {
        // reqwest gives each error of a sent request the request's address,
        // and a build error none, or one that is no web address. So a builder
        // error that names a web address came from sending: a redirect to a
        // `Location` its URL parser refuses, which fails before the redirect
        // policy sees it.
        let sent = error.url().is_some_and(|url| matches!(url.scheme(), "http" | "https"));
        if error.is_builder() && !sent {
            Self::Unmakeable
        } else if error.is_builder() || error.is_redirect() {
            Self::Redirected
        } else if error.is_timeout() {
            Self::Timeout
        } else if let Some(status) = error.status() {
            Self::Status(status.as_u16())
        } else {
            Self::Network
        }
    }
}

#[derive(thiserror::Error)]
pub enum HttpBodyError {
    #[error("HTTP body too large (limit {limit} bytes)")]
    TooLarge { limit: usize },
    #[error("failed to read HTTP body: {}", crate::error_text::CauseChain(.0))]
    Read(#[source] reqwest::Error),
}

impl std::fmt::Debug for HttpBodyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        crate::error_text::debug_as_text(f, "HttpBodyError", self)
    }
}

/// The body of `response`, refused past `max_bytes`. For a response that
/// states its length, `arrived` hears the share of it that is here each time
/// that grows.
pub async fn read_body_capped(
    mut response: reqwest::Response,
    max_bytes: usize,
    arrived: &(dyn Fn(f64) + Send + Sync),
) -> Result<Vec<u8>, HttpBodyError> {
    let stated = response.content_length();
    if let Some(len) = stated {
        if len > max_bytes as u64 {
            return Err(HttpBodyError::TooLarge { limit: max_bytes });
        }
    }

    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(HttpBodyError::Read)? {
        if chunk.len() > max_bytes.saturating_sub(body.len()) {
            return Err(HttpBodyError::TooLarge { limit: max_bytes });
        }
        body.extend_from_slice(&chunk);
        if let Some(len) = stated.filter(|len| *len > 0) {
            arrived(body.len() as f64 / len as f64);
        }
    }
    Ok(body)
}

#[cfg(test)]
#[path = "http_tests.rs"]
mod tests;
