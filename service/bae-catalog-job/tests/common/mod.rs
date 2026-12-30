//! A made-up Cloudflare for the job's tests: buckets behind the calls the job
//! makes, and the service answering from them. The job builds, uploads and
//! switches versions as it does against Cloudflare, and bae's own clients ask
//! the service.

#![expect(dead_code, reason = "each test file uses the parts it needs")]

mod dumps;

pub(crate) use dumps::*;

use axum::body::Bytes;
use axum::extract::{Path as UrlPath, Query, State};
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use bae_catalog_job::{CatalogName, Config, CopyOfData, Outcome, Sources, UpdateError};
use bae_catalog_service::serve::{Bucket, Host, Read, ReadError, Request, Service};
use bae_catalogs::discogs::client::{Discogs, DiscogsClient};
use bae_catalogs::musicbrainz::MusicBrainz;
use bae_util::http::Http;
use serde_json::json;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The buckets of the two copies.
pub(crate) const PRIMARY: &str = "data";
pub(crate) const COPY: &str = "data-weur";

#[derive(Default)]
pub(crate) struct Cloud {
    pub(crate) objects: Mutex<BTreeMap<(String, String), Vec<u8>>>,
    /// The Worker: what it keeps lasts from request to request.
    pub(crate) service: Service,
    pub(crate) now_ms: AtomicU64,
    /// How many of each catalog's next requests are over the limit.
    pub(crate) over_limit: Mutex<HashMap<CatalogName, u32>>,
    /// The bucket each request's data was read from.
    pub(crate) read_from: Mutex<Vec<String>>,
}

struct Served<'a> {
    cloud: &'a Cloud,
    near: &'static str,
}

impl Host for Served<'_> {
    async fn read(&self, read: Read) -> Result<Vec<u8>, ReadError> {
        let bucket = match &read.bucket {
            Bucket::Primary => PRIMARY,
            Bucket::Near => self.near,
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

    fn now_ms(&self) -> u64 {
        self.cloud.now_ms.load(Ordering::SeqCst)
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
        check: check.as_deref(),
    };
    let host = Served { cloud: &cloud, near: PRIMARY };
    let answer = cloud.service.handle(&host, request).await;
    let mut response = (StatusCode::from_u16(answer.status).unwrap(), answer.body).into_response();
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
    let mut objects = cloud.objects.lock().unwrap();
    let at = (bucket, key);
    let ok = |result| axum::Json(json!({ "success": true, "result": result })).into_response();
    match method {
        Method::PUT => {
            let digest = <md5::Md5 as md5::Digest>::digest(&body);
            let etag: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
            objects.insert(at, body.to_vec());
            ok(json!({ "etag": etag }))
        }
        Method::GET => match objects.get(&at) {
            Some(bytes) => bytes.clone().into_response(),
            None => StatusCode::NOT_FOUND.into_response(),
        },
        Method::DELETE => {
            objects.remove(&at);
            ok(json!({}))
        }
        _ => StatusCode::METHOD_NOT_ALLOWED.into_response(),
    }
}

/// A made-up Cloudflare that is listening, and the job's settings for it.
pub(crate) struct Test {
    pub(crate) cloud: Arc<Cloud>,
    pub(crate) origin: String,
    pub(crate) folder: tempfile::TempDir,
    pub(crate) config: Config,
}

impl Test {
    pub(crate) async fn start() -> Self {
        let cloud = Arc::new(Cloud::default());
        let api = "/api/accounts/{account}/r2/buckets/{bucket}/objects";
        let router = Router::new()
            .route(api, get(list))
            .route(&format!("{api}/{{*key}}"), axum::routing::any(object))
            .fallback(serve)
            .with_state(Arc::clone(&cloud));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        bae_util::test_spawn::task(async move {
            axum::serve(listener, router).await.unwrap();
        });
        let folder = tempfile::tempdir().unwrap();
        let report =
            format!("printf '%s\\n' \"$@\" >> '{}'", folder.path().join("reports").display());
        let config = Config {
            api: format!("{origin}/api"),
            account: "an-account".to_string(),
            copies: vec![
                CopyOfData { name: "primary".to_string(), bucket: PRIMARY.to_string() },
                CopyOfData { name: "weur".to_string(), bucket: COPY.to_string() },
            ],
            service: origin.clone(),
            token_command: vec!["echo".to_string(), "a-token".to_string()],
            work: folder.path().join("work"),
            report_command: ["sh", "-c", &report, "sh"].map(str::to_string).to_vec(),
            known: HashMap::from([
                ("musicbrainz".to_string(), vec![mbid(Kind::Release, 1)]),
                ("discogs".to_string(), vec!["1".to_string()]),
            ]),
        };
        Self { cloud, origin, folder, config }
    }

    /// Update `catalog` from the dump in `dump`, with `wait` doing each wait.
    pub(crate) async fn update_waiting<Wait, Waited>(
        &self,
        catalog: CatalogName,
        dump: &Path,
        wait: Wait,
    ) -> Result<Outcome, UpdateError>
    where
        Wait: Fn(Duration) -> Waited,
        Waited: std::future::Future<Output = ()>,
    {
        let sources = Sources::published();
        bae_catalog_job::update(catalog, &self.config, &sources, Some(dump), wait).await
    }

    /// Update `catalog` from the dump in `dump`, with no time passing.
    pub(crate) async fn update(
        &self,
        catalog: CatalogName,
        dump: &Path,
    ) -> Result<Outcome, UpdateError> {
        self.update_waiting(catalog, dump, |_| std::future::ready(())).await
    }

    /// A folder for a dump named `name`.
    pub(crate) fn dump_folder(&self, name: &str) -> PathBuf {
        let folder = self.folder.path().join(name);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// Publish `releases` as MusicBrainz's data.
    pub(crate) async fn publish_musicbrainz(&self, releases: &MusicBrainzData) {
        let folder = self.dump_folder("20260101-000000");
        releases.write(&folder);
        self.update(CatalogName::MusicBrainz, &folder).await.unwrap();
    }

    /// Publish `releases` and `masters` as Discogs' data.
    pub(crate) async fn publish_discogs(&self, masters: &str, releases: &str) {
        let folder = self.dump_folder("20260101");
        write_discogs(&folder, masters, releases);
        self.update(CatalogName::Discogs, &folder).await.unwrap();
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
        std::fs::read_to_string(self.folder.path().join("reports")).unwrap_or_default()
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
