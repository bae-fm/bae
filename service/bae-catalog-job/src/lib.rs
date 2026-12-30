//! The job that updates the catalog service's data: it builds a version of a
//! catalog's files from the catalog's dump.

mod check;
mod decompress;
mod discogs;
mod dumps;
mod files;
mod musicbrainz;
mod storage;
mod update;
mod write;

pub use bae_catalog_service::CatalogName;
pub use dumps::Sources;
pub use update::{update, Config, CopyOfData, Outcome, GRACE};

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use write::Version;

/// Why an update failed.
#[derive(Debug, thiserror::Error)]
pub enum UpdateError {
    #[error("{0}")]
    Build(#[from] BuildError),
    #[error("the settings: {0}")]
    Settings(String),
    #[error("downloading the dump: {0}")]
    Download(String),
    #[error("storage: {0}")]
    Storage(String),
    #[error("checking the upload: {0}")]
    Check(String),
    #[error("running {command}: {why}")]
    Command { command: String, why: String },
    #[error("the job panicked: {0}")]
    Panicked(String),
}

/// What `command` prints, run with its arguments.
async fn run(command: &[String]) -> Result<String, UpdateError> {
    let failed = |why: String| UpdateError::Command {
        command: command.first().cloned().unwrap_or_default(),
        why,
    };
    let (program, arguments) =
        command.split_first().ok_or_else(|| failed("the command is empty".to_string()))?;
    let output = tokio::process::Command::new(program)
        .args(arguments)
        .output()
        .await
        .map_err(|error| failed(error.to_string()))?;
    if !output.status.success() {
        let errors = String::from_utf8_lossy(&output.stderr);
        return Err(failed(format!("it ended with {}: {}", output.status, errors.trim())));
    }
    String::from_utf8(output.stdout).map_err(|error| failed(error.to_string()))
}

/// The bytes of a checksum as text.
fn hex(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(text, "{byte:02x}").expect("writing to a string succeeds");
    }
    text
}

/// Why a version couldn't be built.
#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    #[error("{path}: {error}")]
    File { path: PathBuf, error: std::io::Error },
    #[error("compressing failed: {0}")]
    Compress(std::io::Error),
    #[error("writing failed: {0}")]
    Write(std::io::Error),
    #[error("reading the dump failed: {0}")]
    Dump(std::io::Error),
    #[error("writing JSON failed: {0}")]
    Json(serde_json::Error),
    /// The dump isn't as the job reads it.
    #[error("{0}")]
    Malformed(String),
    /// A built document holds what the service may not give out.
    #[error("a built document holds {0}")]
    Forbidden(&'static str),
}

/// The one file of `directory` whose name ends with `suffix`.
fn dump_file(directory: &Path, suffix: &str) -> Result<PathBuf, BuildError> {
    let mut found = files::entries(directory)?
        .into_iter()
        .filter(|path| path.to_str().is_some_and(|path| path.ends_with(suffix)));
    match (found.next(), found.next()) {
        (Some(path), None) => Ok(path),
        _ => Err(BuildError::Malformed(format!(
            "{} has no one file whose name ends with {suffix}",
            directory.display()
        ))),
    }
}

/// Build a version of `catalog` into `out`, from the dump in the directory
/// `dump`, keeping what the build needs meanwhile in `work`. The version's
/// files are cut into pieces of `piece` bytes. The version is checked before
/// it is returned.
pub(crate) fn build(
    catalog: CatalogName,
    dump: &Path,
    work: &Path,
    out: &Path,
    piece: u64,
) -> Result<(), BuildError> {
    let version = Version::create(out, piece)?;
    files::create_directory(work)?;
    match catalog {
        CatalogName::MusicBrainz => {
            musicbrainz::build(&dump_file(dump, "mbdump.tar.bz2")?, work, version)?;
        }
        CatalogName::Discogs => {
            let releases = dump_file(dump, "_releases.xml.gz")?;
            let masters = dump_file(dump, "_masters.xml.gz")?;
            let dump = discogs::Dump { releases: &releases, masters: &masters };
            discogs::build(&dump, work, version)?;
        }
    }
    check::built(out)
}
