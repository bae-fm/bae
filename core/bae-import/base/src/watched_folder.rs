//! Watched folders.

use crate::WatchedPathError;
use bae_diagnostics::kind_only_error;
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

/// Why a change to the watched folders, or a write about a folder under one,
/// was refused. Nothing of it was written.
#[derive(Debug, thiserror::Error)]
pub enum WatchedFolderRefusal {
    /// The folder lies under no watched folder: the one it was under
    /// stopped being watched.
    #[error("{} is under no watched folder", coven::path_text(.0))]
    Unwatched(PathBuf),
    /// The folder holds, or lies in, a watched folder.
    #[error(
        "watched folders cannot overlap: {} conflicts with {}",
        coven::path_text(folder),
        coven::path_text(watched)
    )]
    Overlap { folder: PathBuf, watched: PathBuf },
    /// A removal named no folder.
    #[error("removing watched folders requires at least one")]
    NoneToRemove,
    /// A folder to stop watching is not watched: it stopped being watched
    /// meanwhile.
    #[error("{} is not a watched folder", coven::path_text(.0))]
    NotWatched(PathBuf),
    /// The folder to watch in place of the ones inside it is watched, or
    /// lies in a watched folder.
    #[error(
        "watching {} in place of the folders inside it: {} already watches it",
        coven::path_text(parent),
        coven::path_text(holder)
    )]
    ParentWatched { parent: PathBuf, holder: PathBuf },
    /// The watched folders inside the one to watch in their place are not
    /// the ones the removal names: they changed meanwhile.
    #[error(
        "watching {} in place of the folders inside it: they are {:?}, not {:?}",
        coven::path_text(parent),
        inside.iter().map(|folder| coven::path_text(folder)).collect::<Vec<_>>(),
        named.iter().map(|folder| coven::path_text(folder)).collect::<Vec<_>>()
    )]
    InsideChanged { parent: PathBuf, inside: Vec<PathBuf>, named: Vec<PathBuf> },
}

kind_only_error!(WatchedFolderRefusal {
    Unwatched,
    Overlap,
    NoneToRemove,
    NotWatched,
    ParentWatched,
    InsideChanged,
});

impl From<WatchedPathError> for crate::ImportError {
    fn from(error: WatchedPathError) -> Self {
        Self::WatchedFolder(error)
    }
}

#[cfg(test)]
#[path = "watched_folder_tests.rs"]
pub mod tests;
