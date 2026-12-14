//! A copy of bae's own folders and files under an app directory, which a
//! test process takes of a device it built once and writes into each test's.
//! coven copies its stores itself (`coven::Coven::copy`).

use super::{AppDir, AppDirError};
use std::path::{Path, PathBuf};

/// The folder of the app directory in which coven keeps one directory per
/// store, which only coven reads and writes.
const COVEN_STORES_DIRNAME: &str = "stores";

/// bae's own folders and files under an app directory, each by its path below
/// the directory (`AppDir::files`).
pub struct AppDirFiles {
    /// Each folder, before the folders and files in it.
    folders: Vec<PathBuf>,
    files: Vec<(PathBuf, Vec<u8>)>,
}

impl AppDir {
    /// bae's own folders and files under this directory, every one but
    /// coven's stores, read while no library of it is open, which
    /// `add_files` writes under another app directory.
    pub fn files(&self) -> Result<AppDirFiles, AppDirError> {
        let mut read = AppDirFiles { folders: Vec::new(), files: Vec::new() };
        read_folder(&self.path, Path::new(""), &mut read)?;
        Ok(read)
    }

    /// Write `files`, which `files` read under another app directory, under
    /// this one. Fails at a file this directory already holds.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: bae's own directory, which coven does not own"
    )]
    pub fn add_files(&self, files: &AppDirFiles) -> Result<(), AppDirError> {
        for folder in &files.folders {
            let path = self.path.join(folder);
            std::fs::create_dir_all(&path)
                .map_err(|error| bae_util::fs::io_error_at(&path, error))?;
        }
        for (file, bytes) in &files.files {
            let path = self.path.join(file);
            let mut written = std::fs::File::create_new(&path)
                .map_err(|error| bae_util::fs::io_error_at(&path, error))?;
            std::io::Write::write_all(&mut written, bytes)
                .map_err(|error| bae_util::fs::io_error_at(&path, error))?;
        }
        Ok(())
    }
}

/// Read the folder `below` of the app directory at `root` into `read`.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: bae's own directory, which coven does not own"
)]
fn read_folder(root: &Path, below: &Path, read: &mut AppDirFiles) -> Result<(), AppDirError> {
    let folder = root.join(below);
    let at = |error| bae_util::fs::io_error_at(&folder, error);
    for entry in std::fs::read_dir(&folder).map_err(at)? {
        let entry = entry.map_err(at)?;
        let relative = below.join(entry.file_name());
        if relative == Path::new(COVEN_STORES_DIRNAME) {
            continue;
        }
        let path = entry.path();
        if entry.file_type().map_err(|error| bae_util::fs::io_error_at(&path, error))?.is_dir() {
            read.folders.push(relative.clone());
            read_folder(root, &relative, read)?;
        } else {
            let bytes =
                std::fs::read(&path).map_err(|error| bae_util::fs::io_error_at(&path, error))?;
            read.files.push((relative, bytes));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "files_copy_tests.rs"]
mod tests;
