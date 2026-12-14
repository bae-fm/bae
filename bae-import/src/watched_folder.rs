//! Watched folders.

use crate::WatchedPathError;
use std::path::PathBuf;
use tracing::warn;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct WatchedFolder {
    pub path: PathBuf,
    /// The text that shows the folder: its last name's escape
    /// (`coven::path_text`), or the whole path's for a root.
    pub name: String,
}

impl WatchedFolder {
    /// The watched folder at `path`, with the text that shows it.
    pub fn from_path(path: PathBuf) -> Self {
        if path.file_name().is_none() {
            warn!(
                "watched folder {} has no final path component; \
                 using the full path as its group name",
                coven::path_text(&path)
            );
        }
        let name = bae_util::path_text::name_text(&path);
        Self { path, name }
    }
}

impl From<WatchedPathError> for crate::ImportError {
    fn from(error: WatchedPathError) -> Self {
        Self::WatchedFolder(error)
    }
}

#[cfg(test)]
#[path = "watched_folder_tests.rs"]
mod tests;
