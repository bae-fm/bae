//! Reading one directory of a watched folder: its files and folders in
//! natural name order, hidden entries and noise files left out.

use super::*;

/// One file a directory listing found.
#[derive(Debug, Clone)]
pub struct FileEntry {
    /// Its path relative to the root the listing reads under.
    pub(crate) path: PathBuf,
    /// Its size in bytes.
    pub(crate) size: u64,
    pub(crate) modified_at_ns: i64,
}

#[derive(Debug)]
pub struct DirectoryListing {
    pub(super) files: Vec<FileEntry>,
    pub(super) directories: Vec<PathBuf>,
}

impl DirectoryListing {
    /// Whether audio lies directly in the directory: a file of an audio kind
    /// that holds bytes.
    pub(super) fn holds_audio(&self) -> bool {
        self.files.iter().any(|file| file.size > 0 && is_audio_file(&file.path))
    }
}

/// The order a directory's entries are listed in: the natural order of their
/// names as shown.
pub(super) fn by_shown_name(left: &Path, right: &Path) -> std::cmp::Ordering {
    let shown = |path: &Path| {
        coven::path_text(Path::new(
            path.file_name().expect("a directory entry path has a file name"),
        ))
    };
    bae_util::natural_order::compare(&shown(left), &shown(right))
}

pub trait DirectoryReader: Send + Sync {
    fn read(
        &self,
        root: &Path,
        directory: &Path,
        cancellation: &ScanCancellation,
    ) -> Result<DirectoryListing, FolderScanError>;

    /// The dates of each of `folders`, directly under `root` and relative to
    /// it, in their order: what a pass walks them newest first by. A folder
    /// whose dates can't be read has none; only a cancelled pass fails this.
    fn folder_times(
        &self,
        root: &Path,
        folders: &[PathBuf],
        cancellation: &ScanCancellation,
    ) -> Result<Vec<FolderTimes>, FolderScanError>;
}

pub struct OsDirectoryReader;

impl DirectoryReader for OsDirectoryReader {
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: reads the person's folder before coven records its files"
    )]
    fn read(
        &self,
        root: &Path,
        directory: &Path,
        cancellation: &ScanCancellation,
    ) -> Result<DirectoryListing, FolderScanError> {
        let absolute = root.join(directory);
        let entries =
            fs::read_dir(&absolute).map_err(|source| FolderScanError::io(&absolute, source))?;
        let mut files = Vec::new();
        let mut directories = Vec::new();
        for entry in entries {
            cancellation.check()?;
            let entry = entry.map_err(|source| FolderScanError::io(&absolute, source))?;
            let path = entry.path();
            let name = entry.file_name();
            if is_hidden_entry(&name) {
                debug!("ignoring hidden folder-scan entry {}", path.display());
                continue;
            }
            let relative = path
                .strip_prefix(root)
                .map_err(|error| FolderScanError::Other(error.to_string()))?
                .to_path_buf();
            let file_type =
                entry.file_type().map_err(|source| FolderScanError::io(&path, source))?;
            // The entry's metadata, or `None` for a folder.
            let metadata = if file_type.is_dir() {
                None
            } else {
                let metadata =
                    entry.metadata().map_err(|source| FolderScanError::io(&path, source))?;
                (!metadata.is_dir() || file_type.is_symlink()).then_some(metadata)
            };
            // A folder is known by its path's bytes, so one whose name isn't
            // valid Unicode is walked like any other.
            let Some(metadata) = metadata else {
                directories.push(relative);
                continue;
            };
            if metadata.is_file() && !is_noise_file(&path) {
                files.push(FileEntry {
                    path: relative,
                    size: metadata.len(),
                    modified_at_ns: file_modified_at_ns(&path, &metadata)?,
                });
            }
        }
        files.sort_by(|left, right| by_shown_name(&left.path, &right.path));
        directories.sort_by(|left, right| by_shown_name(left, right));
        Ok(DirectoryListing { files, directories })
    }

    fn folder_times(
        &self,
        root: &Path,
        folders: &[PathBuf],
        cancellation: &ScanCancellation,
    ) -> Result<Vec<FolderTimes>, FolderScanError> {
        super::folder_times::times_of_folders(root, folders, cancellation)
    }
}

/// The stamp a file is compared by: its modification time as nanoseconds since
/// the Unix epoch, which is how the scan records it and how SQLite stores it.
pub fn file_modified_at_ns(
    path: &Path,
    metadata: &std::fs::Metadata,
) -> Result<i64, FolderScanError> {
    let modified = metadata.modified().map_err(|source| FolderScanError::io(path, source))?;
    let elapsed = modified.duration_since(std::time::UNIX_EPOCH).map_err(|error| {
        FolderScanError::Other(format!(
            "modification time is before the Unix epoch: {}: {error}",
            path.display()
        ))
    })?;
    i64::try_from(elapsed.as_nanos()).map_err(|error| {
        FolderScanError::Other(format!(
            "modification time exceeds SQLite's integer range: {}: {error}",
            path.display()
        ))
    })
}

#[cfg(test)]
#[path = "listing_tests.rs"]
mod tests;
