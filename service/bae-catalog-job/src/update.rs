//! One update of a catalog: the newest dump is built into a new version, the
//! version is uploaded to each copy and looked up through the service, and one
//! write then switches the service to it.
//!
//! The service reads the version the catalog's pointer names, so nothing this
//! job does before that write changes an answer. A job that fails removes what
//! it uploaded, and one that was killed leaves objects no pointer names, which
//! the next run removes.

use crate::dumps::{self, Sources};
use crate::storage::{Buckets, RETRY};
use crate::{files, BuildError, CatalogName, UpdateError};
use bae_catalog_service::format::{self, Current, File, FORMAT, PIECE};
use bae_catalog_service::serve::{CHECK_HEADER, POINTER_KEPT_MS};
use bae_util::error_text::CauseChain;
use bae_util::retry::{is_transient_status, retry_classified, ClassifiedAttempt, Repeat};
use coven::{ClockRef, FileLock, LockMode};
use futures_util::FutureExt;
use reqwest::{Client, Url};
use serde::Deserialize;
use std::collections::HashMap;
use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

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

/// How far an update got, which says what its failure leaves.
enum Stage {
    /// The job has uploaded nothing.
    Before,
    /// This version is uploading or uploaded, and no pointer names it.
    Uploading(String),
    /// The pointer's write failed and the pointer can't be read, so it may
    /// name the upload or the version before.
    Unknown,
    /// The pointer names the new version.
    Switched,
}

/// What the job does the update with.
struct Job<'a> {
    catalog: CatalogName,
    config: &'a Config,
    sources: &'a Sources,
    /// Tells the time, and waits out what the job waits for.
    clock: ClockRef,
    http: Client,
    buckets: Buckets,
    /// The catalog's folder of the work directory.
    work: PathBuf,
}

/// Update `catalog` from the newest dump that `sources` publishes. A failure
/// opens an issue.
pub async fn update(
    catalog: CatalogName,
    config: &Config,
    sources: &Sources,
    clock: ClockRef,
) -> Result<Outcome, UpdateError> {
    let mut stage = Stage::Before;
    let outcome = attempt(catalog, config, sources, clock, &mut stage).await;
    if let Err(failure) = &outcome {
        if let Err(error) = report(catalog, config, failure, &stage).await {
            tracing::error!(catalog = catalog.as_str(), "opening the issue failed: {error}");
        }
    }
    outcome
}

/// The update, and after a failure the removal of what it left.
async fn attempt(
    catalog: CatalogName,
    config: &Config,
    sources: &Sources,
    clock: ClockRef,
    stage: &mut Stage,
) -> Result<Outcome, UpdateError> {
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
        .map_err(|error| UpdateError::Settings(CauseChain(&error).to_string()))?;
    let buckets = Buckets::new(
        http.clone(),
        api,
        config.account.clone(),
        config.token_command.clone(),
        clock.clone(),
    );
    let work = config.work.join(catalog.as_str());
    let job = Job { catalog, config, sources, clock, http, buckets, work };

    let outcome = AssertUnwindSafe(job.run(stage)).catch_unwind().await;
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
    if outcome.is_err() {
        // Each is tried whatever the other does, and what fails is logged:
        // the next run removes what this one couldn't.
        if let Stage::Uploading(version) = stage {
            if let Err(error) = job.remove_version(version).await {
                tracing::error!("removing the uploaded version failed: {error}");
            }
        }
        if let Err(error) = files::remove(&job.work) {
            tracing::error!("removing the local files failed: {error}");
        }
    }
    outcome
}

/// Hold the file at `path` locked, failing when another update holds it.
fn lock(path: &Path) -> Result<FileLock, UpdateError> {
    FileLock::try_lock(files::create(path)?, LockMode::Exclusive)
        .map_err(|error| UpdateError::Settings(format!("another update is running: {error}")))
}

/// Open an issue that says what failed and what the failure left.
async fn report(
    catalog: CatalogName,
    config: &Config,
    failure: &UpdateError,
    stage: &Stage,
) -> Result<(), UpdateError> {
    let name = match catalog {
        CatalogName::MusicBrainz => "MusicBrainz",
        CatalogName::Discogs => "Discogs",
    };
    let left = match stage {
        Stage::Before | Stage::Uploading(_) => "The service stays on the version it has.",
        Stage::Unknown => {
            "The job couldn't read which version the service is on after it wrote the pointer, \
             so it left the upload, and the next run removes the version the pointer doesn't name."
        }
        Stage::Switched => {
            "The service is on the new version, and the job failed after the switch, while it \
             removed what it no longer needs."
        }
    };
    let mut command = config.report_command.clone();
    command.push("--title".to_string());
    command.push(format!("Bug: the catalog service's {name} update fails"));
    command.push(format!(
        "The job that updates the catalog service's {name} data failed. {left} What failed: \
         {failure}. The job runs again on its next schedule."
    ));
    crate::run(&command).await.map(drop)
}

impl Job<'_> {
    /// Seconds since 1970.
    fn now(&self) -> Result<u64, UpdateError> {
        self.clock
            .now()
            .duration_since(UNIX_EPOCH)
            .map(|since| since.as_secs())
            .map_err(|error| UpdateError::Settings(format!("the clock is before 1970: {error}")))
    }

    fn primary(&self) -> Result<&CopyOfData, UpdateError> {
        self.config
            .copies
            .first()
            .ok_or_else(|| UpdateError::Settings("the settings name no copy".to_string()))
    }

    /// The names of the copies each version is uploaded to.
    fn copy_names(&self) -> Vec<String> {
        self.config.copies.iter().map(|copy| copy.name.clone()).collect()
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
    /// no request can still read one. Another format's objects stay until the
    /// current format has a pointer.
    /// The time since the switch is counted from `switched`, or else from the
    /// time the pointer states.
    async fn remove_old(&self, switched: Option<u64>) -> Result<(), UpdateError> {
        let current = self.current().await?;
        let pointer = format::current_key(self.catalog);
        let kept =
            current.as_ref().map(|current| format::version_prefix(self.catalog, &current.version));
        let mut old = Vec::new();
        for copy in &self.config.copies {
            for object in self.buckets.list(&copy.bucket, format::EVERY_FORMAT).await? {
                let named = match format::format_of(self.catalog, &object.key) {
                    // Another catalog's.
                    None => true,
                    Some(FORMAT) => {
                        object.key == pointer
                            || kept.as_ref().is_some_and(|kept| object.key.starts_with(kept))
                    }
                    Some(_) => current.is_none(),
                };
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
            let since = switched.unwrap_or(current.switched);
            let left = (since + GRACE.as_secs()).saturating_sub(self.now()?);
            if left > 0 {
                self.clock.wait_out(Duration::from_secs(left)).await;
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

    /// The update, which records in `stage` how far it got.
    async fn run(&self, stage: &mut Stage) -> Result<Outcome, UpdateError> {
        // What a run that was killed left.
        files::remove(&self.work)?;
        files::create_directory(&self.work)?;
        self.remove_old(None).await?;

        let dump = dumps::newest(&self.http, self.sources, self.catalog, self.clock.now()).await?;
        // A version is named by its dump and when it was built, so that a
        // dump built again is a version of its own.
        let built_from = format!("{}-at-", dump.id);
        if let Some(current) = self.current().await? {
            // A copy the version lacks, as one the service was just given,
            // is filled by building the dump again.
            let filled = self.config.copies.iter().all(|copy| current.copies.contains(&copy.name));
            if current.version.starts_with(&built_from) && filled {
                files::remove(&self.work)?;
                return Ok(Outcome::UpToDate);
            }
        }
        let directory = self.work.join("dump");
        dump.download(&self.http, &directory).await?;

        let version = format!("{built_from}{}", self.now()?);
        let out = self.work.join("version");
        tracing::info!(catalog = self.catalog.as_str(), version, "building");
        crate::build(self.catalog, &directory, &self.work.join("build"), &out, PIECE)?;

        *stage = Stage::Uploading(version.clone());
        self.upload(&version, &out).await?;
        for copy in &self.config.copies {
            self.look_up(&copy.name, &version).await?;
        }
        let switched = self.switch(&version, stage).await?;
        tracing::info!(catalog = self.catalog.as_str(), version, "switched");

        files::remove(&self.work)?;
        self.remove_old(Some(switched)).await?;
        Ok(Outcome::Switched(version))
    }

    /// Write the pointer that names `version`. A failed write may have stored
    /// it all the same, as one whose answer is lost does, so the pointer then
    /// says which version the service is on. Gives when the job knew the switch
    /// had happened, which a write made again may be long after it began.
    async fn switch(&self, version: &str, stage: &mut Stage) -> Result<u64, UpdateError> {
        let current = Current {
            version: version.to_string(),
            copies: self.copy_names(),
            switched: self.now()?,
        };
        let pointer = serde_json::to_vec(&current).map_err(BuildError::Json)?;
        let key = format::current_key(self.catalog);
        let written = self.buckets.put(&self.primary()?.bucket, &key, &pointer).await;
        if let Err(failure) = written {
            match self.current().await {
                Ok(Some(current)) if current.version == version => tracing::warn!(
                    "the pointer's write failed, and the pointer names the new version: {failure}"
                ),
                Ok(_) => return Err(failure),
                Err(error) => {
                    tracing::error!("reading the pointer after its write failed: {error}");
                    *stage = Stage::Unknown;
                    return Err(failure);
                }
            }
        }
        *stage = Stage::Switched;
        self.now()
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
                self.buckets.put(&copy.bucket, &key, &bytes).await?;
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
            let what = format!("looking up {id} in {copy}");
            let (status, body) = retry_classified(self.clock.as_ref(), RETRY, &what, || {
                let request = self.http.get(&address);
                let request = request.header(CHECK_HEADER, format!("{copy}/{version}"));
                self.attempt_look_up(&what, request)
            })
            .await?;
            let answer: serde_json::Value = serde_json::from_slice(&body)
                .map_err(|error| failed(format!("{what} answered {status}: {error}")))?;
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

    /// One try of a look-up: its answer, or a failure that passes and is worth
    /// another try.
    async fn attempt_look_up(
        &self,
        what: &str,
        request: reqwest::RequestBuilder,
    ) -> ClassifiedAttempt<(reqwest::StatusCode, Vec<u8>), UpdateError> {
        let broke_off = |error: reqwest::Error| {
            let failure = UpdateError::Check(format!("{what}: {}", CauseChain(&error)));
            ClassifiedAttempt::Failed(failure, Repeat::AfterBackoff)
        };
        let response = match request.send().await {
            Ok(response) => response,
            Err(error) => return broke_off(error),
        };
        let status = response.status();
        if is_transient_status(status) {
            let told = bae_util::http::told_wait(response.headers(), self.clock.now());
            let failure = UpdateError::Check(format!("{what} answered {status}"));
            return ClassifiedAttempt::Failed(failure, Repeat::transient(told));
        }
        match response.bytes().await {
            Ok(body) => ClassifiedAttempt::Done((status, body.to_vec())),
            Err(error) => broke_off(error),
        }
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
