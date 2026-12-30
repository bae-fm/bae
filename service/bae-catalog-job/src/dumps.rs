//! Finds each catalog's newest dump and downloads it, checking its checksums.

use crate::{files, CatalogName, UpdateError};
use reqwest::Client;
use sha2::{Digest, Sha256};
use std::io::Write as _;
use std::path::Path;
use std::time::SystemTime;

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

async fn text(http: &Client, address: &str) -> Result<String, UpdateError> {
    let response = http.get(address).send().await.map_err(failed)?;
    if !response.status().is_success() {
        return Err(failed(format!("{address} answered {}", response.status())));
    }
    response.text().await.map_err(failed)
}

/// The checksum of `name` in a file of lines `<sha256> <name>`.
fn checksum(sums: &str, name: &str) -> Result<String, UpdateError> {
    sums.lines()
        .filter_map(|line| line.split_once(char::is_whitespace))
        .find(|(_, file)| file.trim().trim_start_matches('*') == name)
        .map(|(sum, _)| sum.to_string())
        .ok_or_else(|| failed(format!("the checksums have no line for {name}")))
}

/// The id of the newest dump that a listing of Discogs's files has releases,
/// masters and checksums of.
fn newest_listed(listing: &str) -> Option<String> {
    let ids = listing.split("discogs_").skip(1).filter_map(|rest| rest.get(..8));
    ids.filter(|id| id.bytes().all(|byte| byte.is_ascii_digit()))
        .filter(|id| {
            ["releases.xml.gz", "masters.xml.gz", "CHECKSUM.txt"]
                .iter()
                .all(|kind| listing.contains(&format!("discogs_{id}_{kind}")))
        })
        .max()
        .map(str::to_string)
}

async fn musicbrainz(http: &Client, folder: &str) -> Result<Dump, UpdateError> {
    let id = text(http, &format!("{folder}/LATEST")).await?.trim().to_string();
    if !names_a_version(&id) {
        return Err(failed(format!("LATEST names no dump: {id:?}")));
    }
    let sums = text(http, &format!("{folder}/{id}/SHA256SUMS")).await?;
    let name = "mbdump.tar.bz2".to_string();
    let file = DumpFile {
        address: format!("{folder}/{id}/{name}"),
        sha256: checksum(&sums, &name)?,
        name,
    };
    Ok(Dump { id, files: vec![file] })
}

async fn discogs(http: &Client, listing: &str, year: i32) -> Result<Dump, UpdateError> {
    // Early in January the year has no dump yet.
    for year in [year, year - 1] {
        let page = text(http, &format!("{listing}/?prefix=data/{year}/")).await?;
        let Some(id) = newest_listed(&page) else { continue };
        let address = |name: &str| format!("{listing}/?download=data%2F{year}%2F{name}");
        let sums = text(http, &address(&format!("discogs_{id}_CHECKSUM.txt"))).await?;
        let files = ["releases", "masters"]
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
    sources: &Sources,
    catalog: CatalogName,
    now: SystemTime,
) -> Result<Dump, UpdateError> {
    match catalog {
        CatalogName::MusicBrainz => musicbrainz(http, &sources.musicbrainz).await,
        CatalogName::Discogs => {
            let year = time::OffsetDateTime::from(now).year();
            discogs(http, &sources.discogs, year).await
        }
    }
}

impl Dump {
    /// Download the dump's files into `directory`, failing unless each is the
    /// bytes its checksum names.
    pub(crate) async fn download(
        &self,
        http: &Client,
        directory: &Path,
    ) -> Result<(), UpdateError> {
        files::create_directory(directory)?;
        for file in &self.files {
            tracing::info!(file = file.name, "downloading");
            let mut response = http.get(&file.address).send().await.map_err(failed)?;
            if !response.status().is_success() {
                return Err(failed(format!("{} answered {}", file.address, response.status())));
            }
            let mut out = files::create(&directory.join(&file.name))?;
            let mut digest = Sha256::new();
            while let Some(chunk) = response.chunk().await.map_err(failed)? {
                digest.update(&chunk);
                out.write_all(&chunk).map_err(crate::BuildError::Write)?;
            }
            let digest = hex::encode(digest.finalize());
            if digest != file.sha256 {
                return Err(failed(format!(
                    "{} is {digest}, and its checksum is {}",
                    file.name, file.sha256
                )));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "dumps_tests.rs"]
mod tests;
