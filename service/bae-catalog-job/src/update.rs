//! One update of a catalog: the newest dump is built into a new version, the
//! version is uploaded to each copy and looked up through the service, and one
//! write then switches the service to it.
//!
//! The service reads the version the catalog's pointer names, so nothing this
//! job does before that write changes an answer. A job that fails removes what
//! it uploaded, and one that was killed leaves objects no pointer names, which
//! the next run removes.

use crate::dumps::{self, Sources};
use crate::storage::Buckets;
use crate::{files, BuildError, CatalogName, UpdateError};
use bae_catalog_service::format::{self, Current, File, PIECE};
use bae_catalog_service::serve::{CHECK_HEADER, POINTER_KEPT_MS};
use coven::{FileLock, LockMode};
use futures_util::FutureExt;
use reqwest::{Client, Url};
use serde::Deserialize;
use std::collections::HashMap;
use std::future::Future;
use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The job's settings, which its install writes.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Cloudflare's API.
    pub api: String,
    pub account: String,
    /// The buckets that have the data, the first one the pointers' too. The
    /// service's Worker binds each under its name.
    pub copies: Vec<CopyOfData>,
    /// The service's address, which the job looks releases up through.
    pub service: String,
    /// The command whose last line of output is a token that may read and
    /// write the buckets.
    pub token_command: Vec<String>,
    /// Where the job downloads and builds.
    pub work: PathBuf,
    /// The command that reports a failure, to which the job adds `--title`,
    /// the title and the text.
    pub report_command: Vec<String>,
    /// Releases that each catalog has, looked up in each new version before
    /// requests read it.
    pub known: HashMap<String, Vec<String>>,
}

/// How long after a switch the version before it is removed: longer than a
/// Worker keeps the pointer it read, and a request that starts on it takes.
pub const GRACE: Duration = Duration::from_millis(POINTER_KEPT_MS + 120_000);

/// One bucket that has the data.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CopyOfData {
    pub name: String,
    pub bucket: String,
}

/// What an update did.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The service is on the newest dump already.
    UpToDate,
    /// The service is on this new version.
    Switched(String),
}

/// What the job does the update with.
struct Job<'a, Wait> {
    catalog: CatalogName,
    config: &'a Config,
    sources: &'a Sources,
    http: Client,
    buckets: Buckets,
    /// The catalog's folder of the work directory.
    work: PathBuf,
    /// Waits for the time it is given.
    wait: Wait,
}

fn now() -> Result<u64, UpdateError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|since| since.as_secs())
        .map_err(|error| UpdateError::Settings(format!("the clock is before 1970: {error}")))
}

/// Update `catalog` from the dump in `local`, or from the newest one that
/// `sources` publishes. A failure is reported once, until an update succeeds.
/// `wait` waits for the time it is given, which the job does before it removes
/// a version that requests may still read.
pub async fn update<Wait, Waited>(
    catalog: CatalogName,
    config: &Config,
    sources: &Sources,
    local: Option<&Path>,
    wait: Wait,
) -> Result<Outcome, UpdateError>
where
    Wait: Fn(Duration) -> Waited,
    Waited: Future<Output = ()>,
{
    files::create_directory(&config.work)?;
    // One update at a time: each removes what no pointer names, which another
    // one's upload is until it switches.
    let _lock = lock(&config.work.join("lock"))?;
    let api = Url::parse(&config.api)
        .map_err(|error| UpdateError::Settings(format!("the API's address: {error}")))?;
    let http = Client::builder()
        .user_agent("catalog-job")
        .connect_timeout(Duration::from_secs(30))
        .read_timeout(Duration::from_secs(300))
        .build()
        .map_err(|error| UpdateError::Settings(error.to_string()))?;
    let buckets =
        Buckets::new(http.clone(), api, config.account.clone(), config.token_command.clone());
    let work = config.work.join(catalog.as_str());
    let job = Job { catalog, config, sources, http, buckets, work, wait };

    let mut uploading = None;
    let outcome = AssertUnwindSafe(job.run(local, &mut uploading)).catch_unwind().await;
    let outcome = match outcome {
        Ok(outcome) => outcome,
        Err(panic) => Err(UpdateError::Panicked(
            panic
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| panic.downcast_ref::<&str>().copied())
                .unwrap_or("with no message")
                .to_string(),
        )),
    };
    let reported = config.work.join(format!("reported-{}", catalog.as_str()));
    match outcome {
        Ok(outcome) => {
            files::remove(&reported)?;
            Ok(outcome)
        }
        Err(failure) => {
            tracing::error!(catalog = catalog.as_str(), "the update failed: {failure}");
            // Each is tried whatever the other does, and what fails is said:
            // the next run removes what this one couldn't.
            if let Some(version) = uploading {
                if let Err(error) = job.remove_version(&version).await {
                    tracing::error!("removing the uploaded version failed: {error}");
                }
            }
            if let Err(error) = files::remove(&job.work) {
                tracing::error!("removing the local files failed: {error}");
            }
            if files::length(&reported)?.is_none() {
                job.report(&failure).await?;
                files::write(&reported, failure.to_string().as_bytes())?;
            }
            Err(failure)
        }
    }
}

/// Hold the file at `path` locked, failing when another update holds it.
fn lock(path: &Path) -> Result<FileLock, UpdateError> {
    FileLock::try_lock(files::create(path)?, LockMode::Exclusive)
        .map_err(|error| UpdateError::Settings(format!("another update is running: {error}")))
}

impl<Wait, Waited> Job<'_, Wait>
where
    Wait: Fn(Duration) -> Waited,
    Waited: Future<Output = ()>,
{
    fn primary(&self) -> Result<&CopyOfData, UpdateError> {
        self.config
            .copies
            .first()
            .ok_or_else(|| UpdateError::Settings("the settings name no copy".to_string()))
    }

    async fn current(&self) -> Result<Option<Current>, UpdateError> {
        let key = format::current_key(self.catalog);
        let bytes = self.buckets.get(&self.primary()?.bucket, &key).await?;
        bytes
            .map(|bytes| {
                serde_json::from_slice(&bytes).map_err(|error| {
                    UpdateError::Storage(format!("the pointer doesn't parse: {error}"))
                })
            })
            .transpose()
    }

    /// Remove every object of the catalog that the pointer doesn't name, once
    /// no request can still read one.
    async fn remove_old(&self) -> Result<(), UpdateError> {
        let current = self.current().await?;
        let pointer = format::current_key(self.catalog);
        let kept =
            current.as_ref().map(|current| format::version_prefix(self.catalog, &current.version));
        let prefix = format::catalog_prefix(self.catalog);
        let mut old = Vec::new();
        for copy in &self.config.copies {
            for object in self.buckets.list(&copy.bucket, &prefix).await? {
                let named = object.key == pointer
                    || kept.as_ref().is_some_and(|kept| object.key.starts_with(kept));
                if !named {
                    old.push((copy.bucket.as_str(), object.key));
                }
            }
        }
        if old.is_empty() {
            return Ok(());
        }
        if let Some(current) = current {
            // The time is what is waited for: a request on the version before
            // may run until then.
            let left = (current.switched + GRACE.as_secs()).saturating_sub(now()?);
            if left > 0 {
                (self.wait)(Duration::from_secs(left)).await;
            }
        }
        for (bucket, key) in old {
            self.buckets.delete(bucket, &key).await?;
        }
        Ok(())
    }

    async fn remove_version(&self, version: &str) -> Result<(), UpdateError> {
        let prefix = format::version_prefix(self.catalog, version);
        for copy in &self.config.copies {
            for object in self.buckets.list(&copy.bucket, &prefix).await? {
                self.buckets.delete(&copy.bucket, &object.key).await?;
            }
        }
        Ok(())
    }

    /// The update. `uploading` names the version from when its upload starts
    /// until the pointer names it.
    async fn run(
        &self,
        local: Option<&Path>,
        uploading: &mut Option<String>,
    ) -> Result<Outcome, UpdateError> {
        // What a run that was killed left.
        files::remove(&self.work)?;
        files::create_directory(&self.work)?;
        self.remove_old().await?;

        let dump = match local {
            Some(directory) => {
                let id = directory
                    .file_name()
                    .and_then(|name| name.to_str())
                    .filter(|name| dumps::names_a_version(name))
                    .ok_or_else(|| {
                        UpdateError::Settings("a dump's folder is named as the dump".to_string())
                    })?;
                (id.to_string(), None)
            }
            None => {
                let dump = dumps::newest(&self.http, self.sources, self.catalog).await?;
                (dump.id.clone(), Some(dump))
            }
        };
        let (id, published) = dump;
        // A version is named by its dump and when it was built, so that a
        // dump built again is a version of its own.
        let built_from = format!("{id}-at-");
        if local.is_none() {
            if let Some(current) = self.current().await? {
                if current.version.starts_with(&built_from) {
                    files::remove(&self.work)?;
                    return Ok(Outcome::UpToDate);
                }
            }
        }
        let directory = match (local, published) {
            (Some(directory), _) => directory.to_path_buf(),
            (None, published) => {
                let directory = self.work.join("dump");
                if let Some(dump) = published {
                    dump.download(&self.http, &directory).await?;
                }
                directory
            }
        };

        let version = format!("{built_from}{}", now()?);
        let out = self.work.join("version");
        tracing::info!(catalog = self.catalog.as_str(), version, "building");
        crate::build(self.catalog, &directory, &self.work.join("build"), &out, PIECE)?;

        *uploading = Some(version.clone());
        self.upload(&version, &out).await?;
        for copy in &self.config.copies {
            self.look_up(&copy.name, &version).await?;
        }
        let current = Current { version: version.clone(), switched: now()? };
        let pointer = serde_json::to_vec(&current).map_err(BuildError::Json)?;
        let key = format::current_key(self.catalog);
        self.buckets.put(&self.primary()?.bucket, &key, pointer).await?;
        *uploading = None;
        tracing::info!(catalog = self.catalog.as_str(), version, "switched");

        files::remove(&self.work)?;
        self.remove_old().await?;
        Ok(Outcome::Switched(version))
    }

    async fn upload(&self, version: &str, built: &Path) -> Result<(), UpdateError> {
        let prefix = format::version_prefix(self.catalog, version);
        for path in files::entries(built)? {
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .filter(|name| is_stored(name))
                .ok_or_else(|| {
                    BuildError::Malformed(format!("{} is no file of a version", path.display()))
                })?;
            let bytes = files::read(&path)?;
            for copy in &self.config.copies {
                tracing::info!(copy = copy.name, name, bytes = bytes.len(), "uploading");
                let key = format!("{prefix}{name}");
                self.buckets.put(&copy.bucket, &key, bytes.clone()).await?;
            }
        }
        Ok(())
    }

    /// Look each known release up in `version` as `copy` has it, through the
    /// service.
    async fn look_up(&self, copy: &str, version: &str) -> Result<(), UpdateError> {
        let failed = |what: String| UpdateError::Check(what);
        let known = self
            .config
            .known
            .get(self.catalog.as_str())
            .filter(|known| !known.is_empty())
            .ok_or_else(|| failed("the settings name no known release".to_string()))?;
        let service = self.config.service.trim_end_matches('/');
        for id in known {
            let address = match self.catalog {
                CatalogName::MusicBrainz => format!("{service}/ws/2/release/{id}?fmt=json"),
                CatalogName::Discogs => format!("{service}/releases/{id}"),
            };
            let response = self
                .http
                .get(&address)
                .header(CHECK_HEADER, format!("{copy}/{version}"))
                .send()
                .await
                .map_err(|error| failed(format!("looking up {id} in {copy}: {error}")))?;
            let status = response.status();
            let answer: serde_json::Value = response.json().await.map_err(|error| {
                failed(format!("looking up {id} in {copy} answered {status}: {error}"))
            })?;
            let found = match &answer["id"] {
                serde_json::Value::String(found) => found == id,
                serde_json::Value::Number(found) => found.to_string() == *id,
                _ => false,
            };
            if !status.is_success() || !found {
                return Err(failed(format!(
                    "looking up {id} in {copy} answered {status}: {answer}"
                )));
            }
        }
        Ok(())
    }

    async fn report(&self, failure: &UpdateError) -> Result<(), UpdateError> {
        let catalog = self.catalog.as_str();
        let mut command = self.config.report_command.clone();
        command.push("--title".to_string());
        command.push(format!("Bug: the catalog service's update of {catalog} fails"));
        command.push(format!(
            "The job that updates the catalog service's {catalog} data failed, and the service \
             stays on the version it has. What failed: {failure}. The job runs again on its next \
             schedule, and reports no failure again until one of its updates succeeds."
        ));
        crate::run(&command).await.map(drop)
    }
}

/// Whether `name` is an object of a version.
fn is_stored(name: &str) -> bool {
    name == "manifest.json"
        || name.split_once('.').is_some_and(|(file, rest)| {
            File::ALL.iter().any(|kind| kind.name() == file)
                && (rest == "index" || rest.bytes().all(|byte| byte.is_ascii_digit()))
        })
}
