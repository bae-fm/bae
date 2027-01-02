//! The job's own files: the dumps it downloads and the versions it builds, in
//! its work directory. coven, which reads and writes a library's files, has no
//! part in them.

use crate::BuildError;
use std::fs::File;
use std::path::{Path, PathBuf};

fn failed(path: &Path) -> impl FnOnce(std::io::Error) -> BuildError + '_ {
    move |error| BuildError::File { path: path.to_path_buf(), error }
}

#[expect(clippy::disallowed_methods, reason = "a file of the job's own")]
pub(crate) fn open(path: &Path) -> Result<File, BuildError> {
    File::open(path).map_err(failed(path))
}

#[expect(clippy::disallowed_methods, reason = "a file of the job's own")]
pub(crate) fn create(path: &Path) -> Result<File, BuildError> {
    File::create(path).map_err(failed(path))
}

#[expect(clippy::disallowed_methods, reason = "a file of the job's own")]
pub(crate) fn create_directory(path: &Path) -> Result<(), BuildError> {
    std::fs::create_dir_all(path).map_err(failed(path))
}

#[expect(clippy::disallowed_methods, reason = "a file of the job's own")]
pub(crate) fn write(path: &Path, bytes: &[u8]) -> Result<(), BuildError> {
    std::fs::write(path, bytes).map_err(failed(path))
}

#[expect(clippy::disallowed_methods, reason = "a file of the job's own")]
pub(crate) fn read(path: &Path) -> Result<Vec<u8>, BuildError> {
    std::fs::read(path).map_err(failed(path))
}

/// The entries of the directory, which has none when it doesn't exist.
#[expect(clippy::disallowed_methods, reason = "a file of the job's own")]
pub(crate) fn entries(directory: &Path) -> Result<Vec<PathBuf>, BuildError> {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(failed(directory)(error)),
    };
    let mut paths = entries
        .map(|entry| entry.map(|entry| entry.path()).map_err(failed(directory)))
        .collect::<Result<Vec<_>, _>>()?;
    paths.sort();
    Ok(paths)
}

/// Remove the file or directory, which may be gone already. An update's disk is
/// at its fullest just before it removes a directory, so each removal of one
/// logs what is in use.
#[expect(clippy::disallowed_methods, reason = "a file of the job's own")]
pub(crate) fn remove(path: &Path) -> Result<(), BuildError> {
    let removed = match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() => {
            let disk = crate::usage::disk(path).map_err(failed(path))?;
            tracing::info!(directory = %path.display(), disk, "removing");
            std::fs::remove_dir_all(path)
        }
        Ok(_) => std::fs::remove_file(path),
        Err(error) => Err(error),
    };
    match removed {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(failed(path)(error)),
        Ok(()) | Err(_) => Ok(()),
    }
}

/// The length of the file at `path`, or `None` when there is none.
#[expect(clippy::disallowed_methods, reason = "a file of the job's own")]
pub(crate) fn length(path: &Path) -> Result<Option<u64>, BuildError> {
    match std::fs::metadata(path) {
        Ok(metadata) => Ok(Some(metadata.len())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(failed(path)(error)),
    }
}
