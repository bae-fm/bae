//! One update of a catalog: the newest dump is built into a new version, the
//! version is uploaded to each copy and looked up through the service, and one
//! write then switches the service to it.
//!
//! The service reads the version the catalog's pointer names, so nothing this
//! job does before that write changes an answer. A job that fails removes what
//! it uploaded, and one that was killed leaves objects no pointer names, which
//! the next run removes.

use crate::dumps::{self, Sources};
use crate::storage::{send_repeating, Buckets};
use crate::{files, BuildError, CatalogName, UpdateError};
use bae_catalog_service::format::{self, Current, File, Manifest, FORMAT, PIECE};
use bae_catalog_service::serve::{CHECK_HEADER, POINTER_KEPT_MS};
use bae_util::error_text::CauseChain;
use coven::{ClockRef, FileLock, LockMode};
use futures_util::FutureExt;
use reqwest::{Client, StatusCode, Url};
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
    /// What each catalog has, looked up in each new version before requests
    /// read it.
    pub known: HashMap<String, Known>,
}

/// The ids of what a catalog has.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Known {
    pub releases: Vec<String>,
    /// An artist with an entry in each of its lists.
    pub artist: String,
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

    /// Whether the version has the files about people.
    async fn has_people(&self, version: &str) -> Result<bool, UpdateError> {
        let key = format::manifest_key(&format::version_prefix(self.catalog, version));
        let bytes = self.buckets.get(&self.primary()?.bucket, &key).await?.ok_or_else(|| {
            UpdateError::Storage(format!("the version {version} has no manifest"))
        })?;
        let manifest: Manifest = serde_json::from_slice(&bytes).map_err(|error| {
            UpdateError::Storage(format!("the manifest doesn't parse: {error}"))
        })?;
        Ok(manifest.files.contains_key(File::PeopleKeys.name()))
    }

    /// The update, which records in `stage` how far it got.
    async fn run(&self, stage: &mut Stage) -> Result<Outcome, UpdateError> {
        // What a run that was killed left.
        files::remove(&self.work)?;
        files::create_directory(&self.work)?;
        self.remove_old(None).await?;

        let clock = self.clock.as_ref();
        let dump = dumps::newest(&self.http, clock, self.sources, self.catalog).await?;
        // A version is named by its dump and when it was built, so that a
        // dump built again is a version of its own.
        let built_from = format!("{}-at-", dump.id);
        if let Some(current) = self.current().await? {
            // A copy the version lacks, as one the service was just given,
            // is filled by building the dump again, and so are files the
            // version lacks.
            let filled = self.config.copies.iter().all(|copy| current.copies.contains(&copy.name));
            if current.version.starts_with(&built_from)
                && filled
                && self.has_people(&current.version).await?
            {
                files::remove(&self.work)?;
                return Ok(Outcome::UpToDate);
            }
        }
        let directory = self.work.join("dump");
        dump.download(&self.http, clock, &directory).await?;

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

    /// Look up what each catalog is known to have in `version` as `copy` has
    /// it, through the service.
    async fn look_up(&self, copy: &str, version: &str) -> Result<(), UpdateError> {
        let failed = |what: String| UpdateError::Check(what);
        let known = self
            .config
            .known
            .get(self.catalog.as_str())
            .filter(|known| !known.releases.is_empty())
            .ok_or_else(|| failed("the settings name no known release".to_string()))?;
        let checked = Checked { job: self, copy, version };
        for id in &known.releases {
            let (path, query) = match self.catalog {
                CatalogName::MusicBrainz => (format!("ws/2/release/{id}"), vec![("fmt", "json")]),
                CatalogName::Discogs => (format!("releases/{id}"), Vec::new()),
            };
            let what = format!("looking up {id} in {copy}");
            let (status, answer) = checked.ask(&what, &path, &query).await?;
            if !status.is_success() || !is(&answer["id"], id) {
                return Err(failed(format!("{what} answered {status}: {answer}")));
            }
        }
        match self.catalog {
            CatalogName::MusicBrainz => checked.musicbrainz_artist(&known.artist).await,
            CatalogName::Discogs => checked.discogs_artist(&known.artist).await,
        }
    }
}

/// Whether `value` is the id `id`, which a catalog writes as text or a number.
fn is(value: &serde_json::Value, id: &str) -> bool {
    match value {
        serde_json::Value::String(found) => found == id,
        serde_json::Value::Number(found) => found.to_string() == id,
        _ => false,
    }
}

/// One copy of a version that the job looks things up in.
struct Checked<'a> {
    job: &'a Job<'a>,
    copy: &'a str,
    version: &'a str,
}

impl Checked<'_> {
    /// The service's status and answer to `path` with `query`, which `what`
    /// names.
    async fn ask(
        &self,
        what: &str,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<(StatusCode, serde_json::Value), UpdateError> {
        let failed = |why: String| UpdateError::Check(why);
        let service = self.job.config.service.trim_end_matches('/');
        let mut address = Url::parse(&format!("{service}/{path}"))
            .map_err(|error| failed(format!("the service's address: {error}")))?;
        if !query.is_empty() {
            address.query_pairs_mut().extend_pairs(query);
        }
        let check = format!("{}/{}", self.copy, self.version);
        let (status, body) =
            send_repeating(self.job.clock.as_ref(), what, UpdateError::Check, || async {
                let request = self.job.http.get(address.clone());
                Ok(request.header(CHECK_HEADER, check.clone()))
            })
            .await?;
        let answer = serde_json::from_slice(&body)
            .map_err(|error| failed(format!("{what} answered {status}: {error}")))?;
        Ok((status, answer))
    }

    /// The answer, which has to succeed. A failure states no part of it, which
    /// may name an artist.
    async fn found(
        &self,
        what: &str,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<serde_json::Value, UpdateError> {
        let what = format!("{what} in {}", self.copy);
        match self.ask(&what, path, query).await? {
            (status, answer) if status.is_success() => Ok(answer),
            (status, _) => Err(UpdateError::Check(format!("{what} answered {status}"))),
        }
    }

    /// The first page of one of an artist's lists, which has to have an entry.
    async fn entry(
        &self,
        what: &str,
        path: &str,
        query: &[(&str, &str)],
        list: &str,
    ) -> Result<(), UpdateError> {
        let answer = self.found(what, path, query).await?;
        match answer[list].as_array().is_some_and(|entries| !entries.is_empty()) {
            true => Ok(()),
            false => Err(UpdateError::Check(format!("{what} in {} found no entry", self.copy))),
        }
    }

    /// A search for the name that the artist's own answer gave has to find the
    /// artist.
    async fn searched(
        &self,
        id: &str,
        path: &str,
        query: &[(&str, &str)],
        list: &str,
    ) -> Result<(), UpdateError> {
        let what = format!("searching the name of artist {id}");
        let answer = self.found(&what, path, query).await?;
        let found = answer[list].as_array().into_iter().flatten().any(|found| is(&found["id"], id));
        match found {
            true => Ok(()),
            false => Err(UpdateError::Check(format!("{what} in {} didn't find them", self.copy))),
        }
    }

    /// The artist's name, from their own answer.
    async fn name(
        &self,
        id: &str,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<String, UpdateError> {
        let what = format!("looking up artist {id}");
        let answer = self.found(&what, path, query).await?;
        match answer["name"].as_str() {
            Some(name) if is(&answer["id"], id) => Ok(name.to_string()),
            _ => Err(UpdateError::Check(format!("{what} in {} answered another", self.copy))),
        }
    }

    async fn musicbrainz_artist(&self, id: &str) -> Result<(), UpdateError> {
        let artist = format!("ws/2/artist/{id}");
        let own = [("inc", "url-rels artist-rels aliases"), ("fmt", "json")];
        let name = self.name(id, &artist, &own).await?;
        let relationships =
            [("inc", "release-group-rels release-rels recording-rels artist-credits")];
        let what = format!("listing the relationships of artist {id}");
        self.entry(&what, &artist, &relationships, "relations").await?;
        let groups = [
            ("artist", id),
            ("inc", "artist-credits"),
            ("release-group-status", "website-default"),
            ("limit", "100"),
            ("offset", "0"),
        ];
        let what = format!("listing the release groups of artist {id}");
        self.entry(&what, "ws/2/release-group", &groups, "release-groups").await?;
        let works =
            [("artist", id), ("inc", "artist-rels work-rels"), ("limit", "100"), ("offset", "0")];
        let what = format!("listing the works of artist {id}");
        self.entry(&what, "ws/2/work", &works, "works").await?;
        let quoted = format!("artist:\"{}\"", name.replace('\\', "\\\\").replace('"', "\\\""));
        let search = [("query", quoted.as_str()), ("limit", "25"), ("fmt", "json")];
        self.searched(id, "ws/2/artist", &search, "artists").await
    }

    async fn discogs_artist(&self, id: &str) -> Result<(), UpdateError> {
        let name = self.name(id, &format!("artists/{id}"), &[]).await?;
        let page = [("sort", "year"), ("sort_order", "asc"), ("page", "1"), ("per_page", "100")];
        let what = format!("listing the releases of artist {id}");
        self.entry(&what, &format!("artists/{id}/releases"), &page, "releases").await?;
        let search = [("type", "artist"), ("q", name.as_str()), ("per_page", "25")];
        self.searched(id, "database/search", &search, "results").await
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
