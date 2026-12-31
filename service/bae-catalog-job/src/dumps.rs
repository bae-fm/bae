//! Finds each catalog's newest dump and downloads it, checking its checksums.

use crate::storage::{send_repeating, RETRY};
use crate::{files, CatalogName, UpdateError};
use bae_util::error_text::CauseChain;
use bae_util::http::told_wait;
use bae_util::retry::{is_transient_status, retry_classified, ClassifiedAttempt, Repeat};
use coven::Clock;
use reqwest::Client;
use sha2::{Digest, Sha256};
use std::io::Write as _;
use std::path::Path;

/// Where the dumps are published.
pub struct Sources {
    /// The folder of MusicBrainz's full exports.
    pub musicbrainz: String,
    /// Discogs' listing of its data dumps.
    pub discogs: String,
}

impl Sources {
    pub fn published() -> Self {
        Self {
            musicbrainz: "https://data.metabrainz.org/pub/musicbrainz/data/fullexport".to_string(),
            discogs: "https://data.discogs.com".to_string(),
        }
    }
}

/// One dump: what names it, and each file the build reads of it.
pub(crate) struct Dump {
    pub(crate) id: String,
    files: Vec<DumpFile>,
}

struct DumpFile {
    name: String,
    address: String,
    sha256: String,
}

fn failed(what: impl std::fmt::Display) -> UpdateError {
    UpdateError::Download(what.to_string())
}

/// Whether `id` can name a version: letters, digits and dashes.
fn names_a_version(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

async fn text(http: &Client, clock: &dyn Clock, address: &str) -> Result<String, UpdateError> {
    let request = || async { Ok(http.get(address)) };
    let (status, body) = send_repeating(clock, address, UpdateError::Download, request).await?;
    if !status.is_success() {
        return Err(failed(format!("{address} answered {status}")));
    }
    String::from_utf8(body).map_err(|error| failed(format!("{address}: {error}")))
}

/// The checksum of `name` in a file of lines `<sha256> <name>`.
fn checksum(sums: &str, name: &str) -> Result<String, UpdateError> {
    sums.lines()
        .filter_map(|line| line.split_once(char::is_whitespace))
        .find(|(_, file)| file.trim().trim_start_matches('*') == name)
        .map(|(sum, _)| sum.to_string())
        .ok_or_else(|| failed(format!("the checksums have no line for {name}")))
}

/// The files of Discogs' dump that the build reads.
const DISCOGS_FILES: [&str; 3] = ["releases", "masters", "artists"];

/// The id of the newest dump that a listing of Discogs's files has releases,
/// masters, artists and checksums of.
fn newest_listed(listing: &str) -> Option<String> {
    let ids = listing.split("discogs_").skip(1).filter_map(|rest| rest.get(..8));
    ids.filter(|id| id.bytes().all(|byte| byte.is_ascii_digit()))
        .filter(|id| {
            let has = |kind: &str| listing.contains(&format!("discogs_{id}_{kind}"));
            has("CHECKSUM.txt") && DISCOGS_FILES.iter().all(|file| has(&format!("{file}.xml.gz")))
        })
        .max()
        .map(str::to_string)
}

async fn musicbrainz(http: &Client, clock: &dyn Clock, folder: &str) -> Result<Dump, UpdateError> {
    let id = text(http, clock, &format!("{folder}/LATEST")).await?.trim().to_string();
    if !names_a_version(&id) {
        return Err(failed(format!("LATEST names no dump: {id:?}")));
    }
    let sums = text(http, clock, &format!("{folder}/{id}/SHA256SUMS")).await?;
    let name = "mbdump.tar.bz2".to_string();
    let file = DumpFile {
        address: format!("{folder}/{id}/{name}"),
        sha256: checksum(&sums, &name)?,
        name,
    };
    Ok(Dump { id, files: vec![file] })
}

async fn discogs(
    http: &Client,
    clock: &dyn Clock,
    listing: &str,
    year: i32,
) -> Result<Dump, UpdateError> {
    // Early in January the year has no dump yet.
    for year in [year, year - 1] {
        let page = text(http, clock, &format!("{listing}/?prefix=data/{year}/")).await?;
        let Some(id) = newest_listed(&page) else { continue };
        let address = |name: &str| format!("{listing}/?download=data%2F{year}%2F{name}");
        let sums = text(http, clock, &address(&format!("discogs_{id}_CHECKSUM.txt"))).await?;
        let files = DISCOGS_FILES
            .iter()
            .map(|kind| {
                let name = format!("discogs_{id}_{kind}.xml.gz");
                Ok(DumpFile { address: address(&name), sha256: checksum(&sums, &name)?, name })
            })
            .collect::<Result<_, UpdateError>>()?;
        return Ok(Dump { id, files });
    }
    Err(failed(format!("Discogs lists no dump of {year} or the year before")))
}

pub(crate) async fn newest(
    http: &Client,
    clock: &dyn Clock,
    sources: &Sources,
    catalog: CatalogName,
) -> Result<Dump, UpdateError> {
    match catalog {
        CatalogName::MusicBrainz => musicbrainz(http, clock, &sources.musicbrainz).await,
        CatalogName::Discogs => {
            let year = time::OffsetDateTime::from(clock.now()).year();
            discogs(http, clock, &sources.discogs, year).await
        }
    }
}

/// One try of a download of `file` into `path`, from its beginning.
async fn attempt(
    http: &Client,
    clock: &dyn Clock,
    file: &DumpFile,
    path: &Path,
) -> ClassifiedAttempt<(), UpdateError> {
    let broken = |error: reqwest::Error| {
        let failure = failed(format!("{}: {}", file.address, CauseChain(&error)));
        ClassifiedAttempt::Failed(failure, Repeat::AfterBackoff)
    };
    let never = |failure| ClassifiedAttempt::Failed(failure, Repeat::Never);
    let mut response = match http.get(&file.address).send().await {
        Ok(response) => response,
        Err(error) => return broken(error),
    };
    let status = response.status();
    if !status.is_success() {
        let failure = failed(format!("{} answered {status}", file.address));
        return match is_transient_status(status) {
            true => {
                let told = told_wait(response.headers(), clock.now());
                ClassifiedAttempt::Failed(failure, Repeat::transient(told))
            }
            false => never(failure),
        };
    }
    let mut out = match files::create(path) {
        Ok(out) => out,
        Err(error) => return never(error.into()),
    };
    let mut digest = Sha256::new();
    loop {
        match response.chunk().await {
            Ok(Some(chunk)) => {
                digest.update(&chunk);
                if let Err(error) = out.write_all(&chunk) {
                    return never(crate::BuildError::Write(error).into());
                }
            }
            Ok(None) => break,
            Err(error) => return broken(error),
        }
    }
    let digest = hex::encode(digest.finalize());
    match digest == file.sha256 {
        true => ClassifiedAttempt::Done(()),
        false => {
            never(failed(format!("{} is {digest}, and its checksum is {}", file.name, file.sha256)))
        }
    }
}

impl Dump {
    /// Download the dump's files into `directory`, failing unless each is the
    /// bytes its checksum names. A download that breaks off starts again from
    /// the file's beginning.
    pub(crate) async fn download(
        &self,
        http: &Client,
        clock: &dyn Clock,
        directory: &Path,
    ) -> Result<(), UpdateError> {
        files::create_directory(directory)?;
        for file in &self.files {
            tracing::info!(file = file.name, "downloading");
            let path = directory.join(&file.name);
            retry_classified(clock, RETRY, &file.name, || attempt(http, clock, file, &path))
                .await?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "dumps_tests.rs"]
mod tests;
