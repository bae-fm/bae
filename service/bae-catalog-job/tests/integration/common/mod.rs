//! A made-up Cloudflare for the job's tests: buckets behind the calls the job
//! makes, and the service answering from them. It publishes made-up dumps too.
//! The job downloads, builds, uploads and switches versions as it does against
//! the real ones, and bae's own clients ask the service.

mod dumps;

pub(crate) use dumps::*;

use axum::body::Bytes;
use axum::extract::{Path as UrlPath, Query, State};
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use bae_catalog_job::{CatalogName, Config, CopyOfData, Known, Outcome, Sources, UpdateError};
use bae_catalog_service::serve::{Bucket, Host, Read, ReadError, Request, Service};
use bae_catalogs::discogs::client::{Discogs, DiscogsClient};
use bae_catalogs::musicbrainz::MusicBrainz;
use bae_util::http::Http;
use bae_util::test_files::TestFolder;
use coven::Clock as _;
use serde_json::json;
use sha2::{Digest as _, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

/// The buckets of the two copies.
pub(crate) const PRIMARY: &str = "data";
pub(crate) const COPY: &str = "data-weur";

/// The artist that each made-up dump of Discogs' artists has for the job to
/// look up: a release of each dump has them.
const ARTIST_ONE: &str = "<artist><id>1</id><name>Artist</name></artist>";

/// What the job looks up of a made-up MusicBrainz dump: release `release` and
/// the artist that [`MusicBrainzData::listed_artist`] gives lists.
pub(crate) fn known_musicbrainz(release: u32) -> Known {
    Known { releases: vec![mbid(Kind::Release, release)], artist: mbid(Kind::Artist, 1) }
}

/// The buckets' objects, by bucket and key.
pub(crate) type Objects = BTreeMap<(String, String), Vec<u8>>;

/// How each write of a catalog's pointer fails.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PointerFault {
    /// The pointer is stored, and the answer says it failed.
    AnswerLost,
    /// The pointer is stored, the answer says it failed, and each later read of
    /// a pointer through the API fails.
    AnswerLostThenUnreadable,
    /// The pointer isn't stored.
    NotStored,
    /// The first write isn't stored and fails after a long time, and the next
    /// one succeeds.
    SlowOnce,
}

pub(crate) struct Cloud {
    pub(crate) objects: Mutex<Objects>,
    /// What the catalogs publish, by path.
    dumps: Mutex<BTreeMap<String, Vec<u8>>>,
    /// The Worker: what it keeps lasts from request to request.
    pub(crate) service: Service,
    /// The time the job and the Worker read.
    pub(crate) time: Arc<coven::FixedClock>,
    pub(crate) pointer_fault: Mutex<Option<PointerFault>>,
    pointer_unreadable: AtomicBool,
    /// How many of the next calls about objects Cloudflare is too busy for.
    pub(crate) busy_calls: Mutex<u32>,
    /// How many of the next removals are made and then answered as failed.
    pub(crate) removal_answers_lost: Mutex<u32>,
    /// Whether each removal of an object fails.
    pub(crate) removals_fail: AtomicBool,
    /// How many of each catalog's next requests are over the limit.
    pub(crate) over_limit: Mutex<HashMap<CatalogName, u32>>,
    /// What the Worker would keep of each failure of the service.
    pub(crate) faults: Mutex<Vec<String>>,
    /// The copy that is near the requests.
    pub(crate) near: Mutex<Option<&'static str>>,
    /// The bucket each read of a stored object was from.
    pub(crate) read_from: Mutex<Vec<String>>,
    /// How many of the next calls about objects Cloudflare refuses the token
    /// of.
    pub(crate) refused_tokens: Mutex<u32>,
    /// How many of the next listings succeed with a null result.
    pub(crate) null_listings: Mutex<u32>,
    /// The published files whose next download breaks off halfway.
    pub(crate) breaking: Mutex<BTreeSet<String>>,
}

struct Served<'a> {
    cloud: &'a Cloud,
    /// The parts of the body sent so far.
    parts: Mutex<Vec<u8>>,
}

impl Host for Served<'_> {
    async fn read(&self, read: Read) -> Result<Vec<u8>, ReadError> {
        let bucket = match &read.bucket {
            Bucket::Primary => PRIMARY,
            Bucket::Named(name) if name == "primary" => PRIMARY,
            Bucket::Named(name) if name == "weur" => COPY,
            Bucket::Named(name) => return Err(ReadError(format!("no copy named {name}"))),
        };
        self.cloud.read_from.lock().unwrap().push(bucket.to_string());
        let objects = self.cloud.objects.lock().unwrap();
        let object = objects
            .get(&(bucket.to_string(), read.key.clone()))
            .ok_or_else(|| ReadError(format!("the object {} is missing", read.key)))?;
        Ok(match read.range {
            Some((offset, length)) => object[offset as usize..(offset + length) as usize].to_vec(),
            None => object.clone(),
        })
    }

    async fn admits(&self, catalog: CatalogName, _address: &str) -> Result<bool, ReadError> {
        let mut over = self.cloud.over_limit.lock().unwrap();
        match over.get_mut(&catalog) {
            Some(left) if *left > 0 => {
                *left -= 1;
                Ok(false)
            }
            _ => Ok(true),
        }
    }

    async fn send(&self, part: Vec<u8>) -> Result<(), ReadError> {
        self.parts.lock().unwrap().extend(part);
        Ok(())
    }

    fn now_ms(&self) -> u64 {
        self.cloud.time.now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64
    }
}

async fn serve(
    State(cloud): State<Arc<Cloud>>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
) -> Response {
    let check = headers.get("x-bae-mirror-check").map(|value| value.to_str().unwrap().to_string());
    let request = Request {
        method: method.as_str(),
        path: uri.path(),
        query: uri.query().unwrap_or(""),
        address: "192.0.2.1",
        near: *cloud.near.lock().unwrap(),
        check: check.as_deref(),
    };
    let host = Served { cloud: &cloud, parts: Mutex::default() };
    let answer = cloud.service.handle(&host, request).await;
    cloud.faults.lock().unwrap().extend(answer.fault);
    let mut body = host.parts.into_inner().unwrap();
    // A failure after a part was sent breaks the body off under the status
    // that was sent with it.
    let status = match body.is_empty() {
        true => answer.status,
        false => 200,
    };
    if status == answer.status {
        body.extend(answer.body);
    }
    let mut response = (StatusCode::from_u16(status).unwrap(), body).into_response();
    response.headers_mut().insert("content-type", "application/json".parse().unwrap());
    for (name, value) in answer.headers {
        response.headers_mut().insert(name, value.parse().unwrap());
    }
    response
}

async fn list(
    State(cloud): State<Arc<Cloud>>,
    UrlPath((_, bucket)): UrlPath<(String, String)>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    // Two objects a page, so that a listing is read page by page.
    const PAGE: usize = 2;
    if let Some(refused) = refusal(&cloud) {
        return refused;
    }
    {
        let mut null = cloud.null_listings.lock().unwrap();
        if *null > 0 {
            *null -= 1;
            return axum::Json(json!({ "success": true, "result": null })).into_response();
        }
    }
    let objects = cloud.objects.lock().unwrap();
    let after = query.get("cursor");
    let mut keys = objects
        .keys()
        .filter(|(has, key)| *has == bucket && key.starts_with(&query["prefix"]))
        .map(|(_, key)| key)
        .filter(|key| after.is_none_or(|after| *key > after));
    let page: Vec<&String> = keys.by_ref().take(PAGE).collect();
    let more = keys.next().is_some();
    let result: Vec<_> = page.iter().map(|key| json!({ "key": key })).collect();
    let info = json!({ "cursor": page.last(), "is_truncated": more });
    axum::Json(json!({ "success": true, "result": result, "result_info": info })).into_response()
}

async fn object(
    State(cloud): State<Arc<Cloud>>,
    method: Method,
    UrlPath((_, bucket, key)): UrlPath<(String, String, String)>,
    body: Bytes,
) -> Response {
    let pointer = key.ends_with("/current");
    if let Some(refused) = refusal(&cloud) {
        return refused;
    }
    {
        let mut busy = cloud.busy_calls.lock().unwrap();
        if *busy > 0 {
            *busy -= 1;
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        }
    }
    let mut objects = cloud.objects.lock().unwrap();
    let at = (bucket, key);
    let ok = |result| axum::Json(json!({ "success": true, "result": result })).into_response();
    let failed = || {
        (StatusCode::INTERNAL_SERVER_ERROR, axum::Json(json!({ "success": false }))).into_response()
    };
    match method {
        Method::PUT => {
            let etag = hex::encode(<md5::Md5 as md5::Digest>::digest(&body));
            // The fault is there for each write of a pointer, as the job makes a
            // failed one again.
            let fault = pointer.then(|| *cloud.pointer_fault.lock().unwrap()).flatten();
            if fault == Some(PointerFault::SlowOnce) {
                *cloud.pointer_fault.lock().unwrap() = None;
                cloud.time.advance(Duration::from_secs(300));
                return failed();
            }
            if fault != Some(PointerFault::NotStored) {
                objects.insert(at, body.to_vec());
            }
            if fault == Some(PointerFault::AnswerLostThenUnreadable) {
                cloud.pointer_unreadable.store(true, Ordering::SeqCst);
            }
            match fault {
                Some(_) => failed(),
                None => ok(json!({ "etag": etag })),
            }
        }
        Method::GET if pointer && cloud.pointer_unreadable.load(Ordering::SeqCst) => failed(),
        Method::GET => match objects.get(&at) {
            Some(bytes) => bytes.clone().into_response(),
            None => StatusCode::NOT_FOUND.into_response(),
        },
        Method::DELETE if cloud.removals_fail.load(Ordering::SeqCst) => failed(),
        Method::DELETE => {
            if objects.remove(&at).is_none() {
                return StatusCode::NOT_FOUND.into_response();
            }
            let mut lost = cloud.removal_answers_lost.lock().unwrap();
            if *lost > 0 {
                *lost -= 1;
                return failed();
            }
            ok(json!({}))
        }
        _ => StatusCode::METHOD_NOT_ALLOWED.into_response(),
    }
}

/// Cloudflare's answer to a call whose token it refuses, while it refuses.
fn refusal(cloud: &Cloud) -> Option<Response> {
    let mut refused = cloud.refused_tokens.lock().unwrap();
    if *refused == 0 {
        return None;
    }
    *refused -= 1;
    let errors = json!([{ "code": 10000, "message": "Authentication error" }]);
    let body = json!({ "success": false, "errors": errors, "result": null });
    Some((StatusCode::FORBIDDEN, axum::Json(body)).into_response())
}

/// The published file at `path`, whose download breaks off halfway when the
/// test says so.
fn published(cloud: &Cloud, path: &str) -> Response {
    let Some(bytes) = cloud.dumps.lock().unwrap().get(path).cloned() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if !cloud.breaking.lock().unwrap().remove(path) {
        return bytes.into_response();
    }
    let half = Bytes::from(bytes[..bytes.len() / 2].to_vec());
    let broken = std::io::Error::other("the connection broke");
    let body = futures_util::stream::iter([Ok(half), Err(broken)]);
    let length = [(axum::http::header::CONTENT_LENGTH, bytes.len().to_string())];
    (length, axum::body::Body::from_stream(body)).into_response()
}

/// A file of MusicBrainz's full exports.
async fn musicbrainz_file(
    State(cloud): State<Arc<Cloud>>,
    UrlPath(path): UrlPath<String>,
) -> Response {
    published(&cloud, &format!("musicbrainz/{path}"))
}

/// Discogs' listing of a year's files, or one of the files.
async fn discogs_files(
    State(cloud): State<Arc<Cloud>>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    if let Some(prefix) = query.get("prefix") {
        let dumps = cloud.dumps.lock().unwrap();
        let prefix = format!("discogs/{prefix}");
        let names: Vec<&str> = dumps.keys().filter_map(|path| path.strip_prefix(&prefix)).collect();
        return names.join("\n").into_response();
    }
    published(&cloud, &format!("discogs/{}", query["download"]))
}

/// A made-up Cloudflare that is listening, and the job's settings for it.
pub(crate) struct Test {
    pub(crate) cloud: Arc<Cloud>,
    pub(crate) origin: String,
    pub(crate) folder: TestFolder,
    pub(crate) config: Config,
    /// The job's clock over the cloud's time, which records each wait and
    /// passes it unless the test holds it.
    pub(crate) job_clock: Arc<coven::PollingClock>,
}

impl Test {
    pub(crate) async fn start() -> Self {
        let now = UNIX_EPOCH + Duration::from_secs(1_782_000_000);
        let cloud = Arc::new(Cloud {
            objects: Mutex::default(),
            dumps: Mutex::default(),
            service: Service::new(),
            time: Arc::new(coven::FixedClock::new(now)),
            pointer_fault: Mutex::default(),
            pointer_unreadable: AtomicBool::new(false),
            busy_calls: Mutex::default(),
            removal_answers_lost: Mutex::default(),
            removals_fail: AtomicBool::new(false),
            over_limit: Mutex::default(),
            faults: Mutex::default(),
            near: Mutex::default(),
            read_from: Mutex::default(),
            refused_tokens: Mutex::default(),
            null_listings: Mutex::default(),
            breaking: Mutex::default(),
        });
        let api = "/api/accounts/{account}/r2/buckets/{bucket}/objects";
        let router = Router::new()
            .route(api, get(list))
            .route(&format!("{api}/{{*key}}"), axum::routing::any(object))
            .route("/dumps/musicbrainz/{*path}", get(musicbrainz_file))
            .route("/dumps/discogs/", get(discogs_files))
            .fallback(serve)
            .with_state(Arc::clone(&cloud));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        bae_util::test_spawn::task(async move {
            axum::serve(listener, router).await.unwrap();
        });
        let folder = TestFolder::new();
        // The reports are appended to a file that starts empty.
        let reports = folder.write("reports", "");
        let report = format!("printf '%s\\n' \"$@\" >> '{}'", reports.display());
        let tokens = folder.write("tokens", "");
        let token = format!("echo asked >> '{}' && echo a-token", tokens.display());
        let config = Config {
            api: format!("{origin}/api"),
            account: "an-account".to_string(),
            copies: vec![
                CopyOfData { name: "primary".to_string(), bucket: PRIMARY.to_string() },
                CopyOfData { name: "weur".to_string(), bucket: COPY.to_string() },
            ],
            service: origin.clone(),
            // Each time the job asks for a token is kept.
            token_command: ["sh", "-c", &token, "sh"].map(str::to_string).to_vec(),
            work: folder.path().join("work"),
            report_command: ["sh", "-c", &report, "sh"].map(str::to_string).to_vec(),
            known: HashMap::from([
                ("musicbrainz".to_string(), known_musicbrainz(1)),
                (
                    "discogs".to_string(),
                    Known { releases: vec!["1".to_string()], artist: "1".to_string() },
                ),
            ]),
        };
        let job_clock = Arc::new(coven::PollingClock::new(Arc::clone(&cloud.time)));
        Self { cloud, origin, folder, config, job_clock }
    }

    /// A made-up Cloudflare whose buckets start with `objects`.
    pub(crate) async fn over(objects: &Objects) -> Self {
        let test = Self::start().await;
        *test.cloud.objects.lock().unwrap() = objects.clone();
        test
    }

    pub(crate) fn objects(&self) -> Objects {
        self.cloud.objects.lock().unwrap().clone()
    }

    /// Publish `data` as MusicBrainz's dump `id`, which is then its newest.
    pub(crate) fn musicbrainz_dump(&self, id: &str, data: &MusicBrainzData) {
        let archive = data.archive();
        let sums = format!("{} *mbdump.tar.bz2\n", hex::encode(Sha256::digest(&archive)));
        let mut dumps = self.cloud.dumps.lock().unwrap();
        dumps.insert("musicbrainz/LATEST".to_string(), format!("{id}\n").into_bytes());
        dumps.insert(format!("musicbrainz/{id}/SHA256SUMS"), sums.into_bytes());
        dumps.insert(format!("musicbrainz/{id}/mbdump.tar.bz2"), archive);
    }

    /// Publish `artists`, `masters` and `releases` as Discogs' dump `id`,
    /// which starts with its year.
    pub(crate) fn discogs_dump(&self, id: &str, artists: &str, masters: &str, releases: &str) {
        let folder = format!("discogs/data/{}", &id[..4]);
        let mut dumps = self.cloud.dumps.lock().unwrap();
        let mut sums = String::new();
        for (kind, elements) in [("artists", artists), ("masters", masters), ("releases", releases)]
        {
            let name = format!("discogs_{id}_{kind}.xml.gz");
            let file = discogs_file(kind, elements);
            sums += &format!("{} *{name}\n", hex::encode(Sha256::digest(&file)));
            dumps.insert(format!("{folder}/{name}"), file);
        }
        dumps.insert(format!("{folder}/discogs_{id}_CHECKSUM.txt"), sums.into_bytes());
    }

    /// Change the bytes of a published file, so that it differs from its
    /// checksum.
    pub(crate) fn damage_dump(&self, path: &str) {
        self.cloud.dumps.lock().unwrap().get_mut(path).expect("a published file").push(0);
    }

    /// Update `catalog` from the newest published dump.
    pub(crate) async fn update(&self, catalog: CatalogName) -> Result<Outcome, UpdateError> {
        let sources = Sources {
            musicbrainz: format!("{}/dumps/musicbrainz", self.origin),
            discogs: format!("{}/dumps/discogs", self.origin),
        };
        bae_catalog_job::update(catalog, &self.config, &sources, self.job_clock.clone()).await
    }

    /// Publish `releases` as MusicBrainz's data, and update the service to it.
    pub(crate) async fn publish_musicbrainz(&self, releases: &MusicBrainzData) {
        self.musicbrainz_dump("20260101-000000", releases);
        self.update(CatalogName::MusicBrainz).await.unwrap();
    }

    /// Publish `releases` and `masters` as Discogs' data, with the artist
    /// the job looks up, and update the service to it.
    pub(crate) async fn publish_discogs(&self, masters: &str, releases: &str) {
        self.publish_discogs_artists(ARTIST_ONE, masters, releases).await;
    }

    pub(crate) async fn publish_discogs_artists(
        &self,
        artists: &str,
        masters: &str,
        releases: &str,
    ) {
        self.discogs_dump("20260101", artists, masters, releases);
        self.update(CatalogName::Discogs).await.unwrap();
    }

    /// How many times the job asked for a token.
    pub(crate) fn tokens_asked(&self) -> usize {
        self.folder.read_text("tokens").lines().count()
    }

    /// Have the next download of a published file break off halfway.
    pub(crate) fn break_dump(&self, path: &str) {
        assert!(self.cloud.dumps.lock().unwrap().contains_key(path), "no published {path}");
        self.cloud.breaking.lock().unwrap().insert(path.to_string());
    }

    /// The clients' transport to the service, and the clock their waits pass
    /// on.
    pub(crate) fn http(&self) -> (Http, Arc<coven::PollingClock>) {
        let fixed = Arc::new(coven::FixedClock::new(std::time::UNIX_EPOCH));
        let clock = Arc::new(coven::PollingClock::new(fixed));
        let http = Http::for_test()
            .serve("musicbrainz.org", &self.origin)
            .serve("api.discogs.com", &self.origin)
            .on_clock(clock.clone());
        (http, clock)
    }

    pub(crate) fn musicbrainz(&self) -> MusicBrainz {
        MusicBrainz::for_test(self.http().0)
    }

    pub(crate) fn discogs(&self) -> DiscogsClient {
        DiscogsClient::new(Arc::new(Discogs::for_test(self.http().0)), "no-key".to_string())
    }

    /// The service's answer to `path`, as its status, headers and body.
    pub(crate) async fn ask(
        &self,
        path: &str,
    ) -> (u16, reqwest::header::HeaderMap, serde_json::Value) {
        let response = reqwest::get(format!("{}{path}", self.origin)).await.unwrap();
        let status = response.status().as_u16();
        let headers = response.headers().clone();
        (status, headers, response.json().await.unwrap())
    }

    pub(crate) fn reports(&self) -> String {
        self.folder.read_text("reports")
    }

    /// The keys a bucket has that start with `prefix`.
    pub(crate) fn keys(&self, bucket: &str, prefix: &str) -> Vec<String> {
        let objects = self.cloud.objects.lock().unwrap();
        objects
            .keys()
            .filter(|(has, key)| has == bucket && key.starts_with(prefix))
            .map(|(_, key)| key.clone())
            .collect()
    }
}
