//! Answering a request: which catalog it is for, the limit on requests, what it
//! asks, and the version of the data that answers it.

use crate::catalog::{Blocks, Catalog, People, Reader};
use crate::format::{self, Current, Damaged, File};
use crate::{discogs, musicbrainz, CatalogName};
use std::future::Future;
use std::sync::{Arc, Mutex, MutexGuard};

/// How long a catalog's pointer is kept before the next request reads it
/// again. The job waits longer than this after a switch before it deletes the
/// version it switched from.
pub const POINTER_KEPT_MS: u64 = 60_000;

/// How long a request over the limit is told to wait: the period the limit
/// counts over.
pub const RETRY_AFTER_SECONDS: u64 = 10;

/// The header the update job names a copy and a version in, `weur/1234`, to
/// look releases up in a version before requests read it.
pub const CHECK_HEADER: &str = "x-bae-mirror-check";

/// Which bucket an object is read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bucket {
    /// The bucket of the catalogs' pointers, which has a copy of the data too.
    Primary,
    /// The copy of the data of this name.
    Named(String),
}

/// What a stored object is read for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Read {
    pub bucket: Bucket,
    pub key: String,
    /// The offset and length of the bytes, or the whole object.
    pub range: Option<(u64, u64)>,
}

/// Why a stored object couldn't be read.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct ReadError(pub String);

/// What runs the service: the storage it reads and the count of requests it is
/// limited by.
pub trait Host: Sync {
    fn read(&self, read: Read) -> impl Future<Output = Result<Vec<u8>, ReadError>> + Send;

    /// Send the next part of the body of a response whose status is 200, and
    /// return once the caller takes more. A long answer is sent in parts, so
    /// that it is never whole in memory. A request that fails after a part was
    /// sent has a response whose status says so, and the caller then breaks
    /// the body off.
    fn send(&self, part: Vec<u8>) -> impl Future<Output = Result<(), ReadError>> + Send;

    /// Count a request of `catalog` from `address`, and say whether it is
    /// within the limit.
    fn admits(
        &self,
        catalog: CatalogName,
        address: &str,
    ) -> impl Future<Output = Result<bool, ReadError>> + Send;

    /// Milliseconds since 1970.
    fn now_ms(&self) -> u64;
}

/// One request.
#[derive(Debug)]
pub struct Request<'a> {
    pub method: &'a str,
    /// The path, percent-encoded as it was sent.
    pub path: &'a str,
    /// The query string without its `?`.
    pub query: &'a str,
    /// The internet address it came from, which the limit counts by and
    /// nothing keeps.
    pub address: &'a str,
    /// The name of the copy of the data near where the request came from, when
    /// that part of the world has one.
    pub near: Option<&'a str>,
    /// The [`CHECK_HEADER`] header.
    pub check: Option<&'a str>,
}

/// One answer.
#[derive(Debug)]
pub struct Response {
    pub status: u16,
    /// Headers beside the content type, which is always JSON.
    pub headers: Vec<(&'static str, String)>,
    /// The body, or what follows the parts the request sent.
    pub body: Vec<u8>,
    /// What went wrong, when the failure is the service's own.
    pub fault: Option<String>,
}

/// Why a request has no document to answer with.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Failure {
    /// The service doesn't support the request.
    #[error("{0}")]
    Unsupported(String),
    /// The data has no such thing.
    #[error("not found")]
    NotFound,
    /// The service failed.
    #[error("{0}")]
    Fault(String),
}

impl Failure {
    pub(crate) fn unsupported(why: impl Into<String>) -> Self {
        Self::Unsupported(why.into())
    }
}

impl From<ReadError> for Failure {
    fn from(error: ReadError) -> Self {
        Failure::Fault(error.to_string())
    }
}

impl From<Damaged> for Failure {
    fn from(error: Damaged) -> Self {
        Failure::Fault(error.to_string())
    }
}

/// A request's query parameters: those the service supports for its path, each
/// once unless it may repeat.
pub(crate) struct Params(Vec<(String, String)>);

impl Params {
    pub(crate) fn parse(query: &str, allowed: &[&str], repeated: &[&str]) -> Result<Self, Failure> {
        let mut params: Vec<(String, String)> = Vec::new();
        for (name, value) in form_urlencoded::parse(query.as_bytes()) {
            if !allowed.contains(&name.as_ref()) {
                let why = format!("The service doesn't support the parameter {name}.");
                return Err(Failure::unsupported(why));
            }
            if !repeated.contains(&name.as_ref()) && params.iter().any(|(had, _)| *had == name) {
                return Err(Failure::unsupported(format!("Send the parameter {name} once.")));
            }
            params.push((name.into_owned(), value.into_owned()));
        }
        Ok(Self(params))
    }

    pub(crate) fn get(&self, name: &str) -> Option<&str> {
        self.0.iter().find(|(had, _)| had == name).map(|(_, value)| value.as_str())
    }

    pub(crate) fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a str> {
        self.0.iter().filter(move |(had, _)| had == name).map(|(_, value)| value.as_str())
    }

    /// The parameter as a number in `range`, or `default` where it is absent.
    pub(crate) fn number(
        &self,
        name: &str,
        default: usize,
        range: std::ops::RangeInclusive<usize>,
    ) -> Result<usize, Failure> {
        let Some(value) = self.get(name) else { return Ok(default) };
        value.parse().ok().filter(|number| range.contains(number)).ok_or_else(|| {
            Failure::unsupported(format!(
                "Send {name} as a number from {} to {}.",
                range.start(),
                range.end()
            ))
        })
    }
}

/// The bytes of a part of a long answer.
const PART: usize = 256 * 1024;

/// An answer's body as it is put together, sent in parts once it is long.
pub(crate) struct Parts<'a, H> {
    host: &'a H,
    bytes: Vec<u8>,
}

impl<'a, H: Host> Parts<'a, H> {
    pub(crate) fn new(host: &'a H) -> Self {
        Self { host, bytes: Vec::new() }
    }

    /// Add `more` to the body, after sending what it has when that is a part.
    pub(crate) async fn push(&mut self, more: &[u8]) -> Result<(), Failure> {
        if self.bytes.len() >= PART {
            self.host.send(std::mem::take(&mut self.bytes)).await?;
        }
        self.bytes.extend_from_slice(more);
        Ok(())
    }

    /// The rest of the body, which ends with `after`.
    pub(crate) fn end(mut self, after: &[u8]) -> Vec<u8> {
        self.bytes.extend_from_slice(after);
        self.bytes
    }
}

/// A JSON array of documents that are each JSON already, between `before` and
/// `after`.
pub(crate) fn array(before: &str, documents: &[Vec<u8>], after: &str) -> Vec<u8> {
    let mut out = before.as_bytes().to_vec();
    out.push(b'[');
    for (position, document) in documents.iter().enumerate() {
        if position > 0 {
            out.push(b',');
        }
        out.extend_from_slice(document);
    }
    out.push(b']');
    out.extend_from_slice(after.as_bytes());
    out
}

/// The service: what it keeps between requests.
pub struct Service {
    state: Mutex<State>,
}

struct State {
    pointers: [Option<Pointer>; 2],
    /// The versions opened, newest last. A request keeps its own reference, so
    /// one dropped here still answers the requests reading it.
    opened: Vec<Opened>,
}

/// A version the service has open, with the indexes of its people files, which
/// the first request about people reads, and the blocks of it read lately.
/// Blocks are kept only of the version a catalog's pointer names: one that was
/// replaced answers the requests of the pointer's last minute, and keeping its
/// blocks too would pass the Worker's memory limit.
struct Opened {
    catalog: Arc<Catalog>,
    people: Option<Arc<People>>,
    blocks: Blocks,
}

struct Pointer {
    current: Current,
    read_at_ms: u64,
}

/// The catalogs kept open: each catalog's current version, and the one before
/// for the requests of the pointer's last minute.
const KEPT_OPEN: usize = 4;

fn index(catalog: CatalogName) -> usize {
    match catalog {
        CatalogName::MusicBrainz => 0,
        CatalogName::Discogs => 1,
    }
}

impl Service {
    /// A service that has read nothing yet.
    pub const fn new() -> Self {
        Self { state: Mutex::new(State { pointers: [None, None], opened: Vec::new() }) }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        // Nothing panics while the lock is held: it guards lookups and pushes.
        self.state.lock().expect("the service's state lock is poisoned")
    }

    pub async fn handle<H: Host>(&self, host: &H, request: Request<'_>) -> Response {
        let catalog = if request.path.starts_with("/ws/2/") {
            CatalogName::MusicBrainz
        } else {
            CatalogName::Discogs
        };
        let mut response = match self.answer(host, catalog, &request).await {
            Ok(response) => response,
            Err(failure) => failed(catalog, failure),
        };
        // A check names a copy and a version of the caller's choosing, which a
        // failure's text would quote. The job, which sends it, reports what
        // the check answered.
        if request.check.is_some() {
            response.fault = None;
        }
        response
    }

    async fn answer<H: Host>(
        &self,
        host: &H,
        catalog: CatalogName,
        request: &Request<'_>,
    ) -> Result<Response, Failure> {
        if !host.admits(catalog, request.address).await? {
            return Ok(refused(catalog));
        }
        if request.method != "GET" {
            return Err(Failure::unsupported("The service answers GET requests only."));
        }
        // What the request asks is read before storage is, so that a request
        // the service doesn't support costs nothing.
        let body = match catalog {
            CatalogName::MusicBrainz => {
                let question = musicbrainz::Question::parse(request.path, request.query)?;
                let open = self.open(host, catalog, request).await?;
                question.answer(&Reader::new(self, &open, host)).await?
            }
            CatalogName::Discogs => {
                let question = discogs::Question::parse(request.path, request.query)?;
                let open = self.open(host, catalog, request).await?;
                question.answer(&Reader::new(self, &open, host)).await?
            }
        };
        Ok(Response { status: 200, headers: Vec::new(), body, fault: None })
    }

    /// The version of `catalog` this request reads, from its start to its end.
    async fn open<H: Host>(
        &self,
        host: &H,
        catalog: CatalogName,
        request: &Request<'_>,
    ) -> Result<Arc<Catalog>, Failure> {
        let (bucket, version) = match request.check {
            Some(check) => {
                let named = |part: &str| {
                    !part.is_empty()
                        && part.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
                };
                let (copy, version) = check
                    .split_once('/')
                    .filter(|(copy, version)| named(copy) && named(version))
                    .ok_or_else(|| {
                        Failure::unsupported("Name a copy and a version in the check header.")
                    })?;
                (Bucket::Named(copy.to_string()), version.to_string())
            }
            None => {
                let current = self.current(host, catalog).await?;
                // The near copy is read once the pointer says it has the
                // version, which a copy the job has not filled yet doesn't.
                let near = request.near.filter(|near| current.copies.iter().any(|has| has == near));
                let bucket = near.map_or(Bucket::Primary, |near| Bucket::Named(near.to_string()));
                (bucket, current.version)
            }
        };
        let found = self
            .state()
            .opened
            .iter()
            .find(|opened| opened.catalog.is(catalog, &bucket, &version))
            .map(|opened| Arc::clone(&opened.catalog));
        if let Some(open) = found {
            return Ok(open);
        }
        // Two requests of a new isolate may both open it, and both read the
        // same few megabytes: an isolate's requests can't await each other's
        // reads. One of the two is kept.
        let open = Arc::new(Catalog::open(host, catalog, bucket, version).await?);
        let mut state = self.state();
        if let Some(first) = state.opened.iter().find(|opened| opened.catalog.same_version(&open)) {
            return Ok(Arc::clone(&first.catalog));
        }
        state.opened.push(Opened {
            catalog: Arc::clone(&open),
            people: None,
            blocks: Blocks::default(),
        });
        if state.opened.len() > KEPT_OPEN {
            state.opened.remove(0);
        }
        Ok(open)
    }

    /// The indexes of the people files of `catalog`, when the service has them.
    pub(crate) fn kept_people(&self, catalog: &Catalog) -> Option<Arc<People>> {
        let state = self.state();
        let opened = state.opened.iter().find(|opened| opened.catalog.same_version(catalog))?;
        opened.people.clone()
    }

    /// Keep the indexes of the people files of `catalog` while the service has
    /// the version open, and give the ones to read with: those another request
    /// kept first, or `read`.
    pub(crate) fn keep_people(&self, catalog: &Catalog, read: Arc<People>) -> Arc<People> {
        let mut state = self.state();
        match state.opened.iter_mut().find(|opened| opened.catalog.same_version(catalog)) {
            Some(opened) => Arc::clone(opened.people.get_or_insert(read)),
            None => read,
        }
    }

    /// The block at `at` of `catalog`, when the service has it.
    pub(crate) fn kept_block(&self, catalog: &Catalog, at: (File, u64)) -> Option<Arc<[u8]>> {
        let mut state = self.state();
        let opened = state.opened.iter_mut().find(|opened| opened.catalog.same_version(catalog))?;
        opened.blocks.get(at)
    }

    /// Keep a block of `catalog` for later requests, when the service still has
    /// the version open and the catalog's pointer names it.
    pub(crate) fn keep_block(&self, catalog: &Catalog, at: (File, u64), block: Arc<[u8]>) {
        let mut state = self.state();
        let State { pointers, opened } = &mut *state;
        let named = pointers[index(catalog.name())]
            .as_ref()
            .is_some_and(|pointer| pointer.current.version == catalog.version());
        let opened = opened.iter_mut().find(|opened| opened.catalog.same_version(catalog));
        if let Some(opened) = opened.filter(|_| named) {
            opened.blocks.put(at, block);
        }
    }

    /// The catalog's pointer.
    async fn current<H: Host>(&self, host: &H, catalog: CatalogName) -> Result<Current, Failure> {
        let now = host.now_ms();
        if let Some(pointer) = &self.state().pointers[index(catalog)] {
            if now.saturating_sub(pointer.read_at_ms) < POINTER_KEPT_MS {
                return Ok(pointer.current.clone());
            }
        }
        let read = Read { bucket: Bucket::Primary, key: format::current_key(catalog), range: None };
        let bytes = host.read(read).await?;
        let current: Current = serde_json::from_slice(&bytes)
            .map_err(|error| Failure::Fault(format!("the pointer doesn't parse: {error}")))?;
        let mut state = self.state();
        state.pointers[index(catalog)] =
            Some(Pointer { current: current.clone(), read_at_ms: now });
        for opened in &mut state.opened {
            let version = &opened.catalog;
            if version.name() == catalog && version.version() != current.version {
                opened.blocks = Blocks::default();
            }
        }
        drop(state);
        Ok(current)
    }
}

/// The answer to a request over the limit, as each catalog gives its own.
fn refused(catalog: CatalogName) -> Response {
    let retry = ("retry-after", RETRY_AFTER_SECONDS.to_string());
    match catalog {
        CatalogName::MusicBrainz => Response {
            status: 503,
            headers: vec![retry, ("x-ratelimit-zone", "per-ip".to_string())],
            body: br#"{"error":"Your requests are exceeding the allowable rate limit."}"#.to_vec(),
            fault: None,
        },
        CatalogName::Discogs => Response {
            status: 429,
            headers: vec![retry],
            body: br#"{"message":"You are making requests too quickly."}"#.to_vec(),
            fault: None,
        },
    }
}

/// The answer to a request that has no document. A failure of the service is
/// never a 404 or an empty list, which would say the catalog has no such thing,
/// and names no rate zone, which would say the request was over the limit.
fn failed(catalog: CatalogName, failure: Failure) -> Response {
    let (status, message, fault) = match failure {
        Failure::Unsupported(why) => (400, why, None),
        Failure::NotFound => (404, "Not Found".to_string(), None),
        Failure::Fault(fault) => (500, "The service failed to answer.".to_string(), Some(fault)),
    };
    let name = match catalog {
        CatalogName::MusicBrainz => "error",
        CatalogName::Discogs => "message",
    };
    let body = serde_json::json!({ name: message }).to_string().into_bytes();
    Response { status, headers: Vec::new(), body, fault }
}
