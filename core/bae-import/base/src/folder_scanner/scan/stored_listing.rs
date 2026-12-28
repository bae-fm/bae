//! The directories of a watched folder as its scan stored them: the files its
//! entries hold, listed in the order a read of the directory lists them.

use super::listing::by_shown_name;
use super::*;
use std::collections::BTreeSet;

/// Lists directories from what a scan stored, and opens none. A walk through
/// it reads a folder again as the last scan found it.
pub struct StoredDirectoryReader {
    /// By path relative to the watched folder.
    directories: HashMap<PathBuf, StoredDirectory>,
}

#[derive(Default)]
struct StoredDirectory {
    files: HashMap<PathBuf, FileEntry>,
    directories: BTreeSet<PathBuf>,
}

impl StoredDirectoryReader {
    /// The directories of the watched folder `root` that hold the files of
    /// `entries`, none of which is still downloading: a scan stores no files of
    /// a folder that is, so its caller refuses one.
    pub fn new(root: &Path, entries: &[FolderEntry]) -> Result<Self, FolderScanError> {
        let mut reader = Self { directories: HashMap::new() };
        for entry in entries {
            match entry {
                FolderEntry::Release(
                    ScanItem::Discovered(candidate) | ScanItem::Valid(candidate),
                ) => {
                    for file in &candidate.files.files {
                        reader.insert(root, &file.file.version)?;
                    }
                }
                FolderEntry::Release(ScanItem::Invalid(candidate)) => {
                    for file in &candidate.files {
                        reader.insert(root, &file.file)?;
                    }
                }
                FolderEntry::Sidecar(sidecar) => match &sidecar.files {
                    SidecarFiles::Valid(files) => {
                        for file in files {
                            reader.insert(root, &file.file.version)?;
                        }
                    }
                    SidecarFiles::Invalid(files) => {
                        for file in files {
                            reader.insert(root, &file.file)?;
                        }
                    }
                    SidecarFiles::Downloading | SidecarFiles::ReleaseDownloading => panic!(
                        "{} is still downloading, so the store holds none of its files",
                        coven::path_text(&sidecar.folder)
                    ),
                },
            }
        }
        Ok(reader)
    }

    fn insert(&mut self, root: &Path, file: &FileVersion) -> Result<(), FolderScanError> {
        let path = file
            .path
            .strip_prefix(root)
            .map_err(|error| FolderScanError::Other(error.to_string()))?
            .to_path_buf();
        let mut below = path.clone();
        while below.pop() {
            let directory = self.directories.entry(below.clone()).or_default();
            // The first directory above the file lists the file, and each one
            // above that lists the directory below it.
            let child = path
                .ancestors()
                .find(|child| child.parent() == Some(below.as_path()))
                .expect("a path below a directory has a part directly in it");
            if child == path {
                directory.files.insert(
                    path.clone(),
                    FileEntry {
                        path: path.clone(),
                        size: file.size,
                        modified_at_ns: file.modified_at_ns,
                    },
                );
            } else {
                directory.directories.insert(child.to_path_buf());
            }
        }
        Ok(())
    }
}

impl DirectoryReader for StoredDirectoryReader {
    fn read(
        &self,
        root: &Path,
        directory: &Path,
        cancellation: &ScanCancellation,
    ) -> Result<DirectoryListing, FolderScanError> {
        cancellation.check()?;
        let stored = self.directories.get(directory).ok_or_else(|| {
            FolderScanError::Other(format!(
                "no scan stored a file in {}",
                coven::path_text(&root.join(directory))
            ))
        })?;
        let mut files: Vec<FileEntry> = stored.files.values().cloned().collect();
        let mut directories: Vec<PathBuf> = stored.directories.iter().cloned().collect();
        files.sort_by(|left, right| by_shown_name(&left.path, &right.path));
        directories.sort_by(|left, right| by_shown_name(left, right));
        Ok(DirectoryListing { files, directories })
    }

    /// A walk of one folder orders no folders by date.
    fn folder_times(
        &self,
        _root: &Path,
        _folders: &[PathBuf],
        _cancellation: &ScanCancellation,
    ) -> Result<Vec<FolderTimes>, FolderScanError> {
        Err(FolderScanError::Other("a stored folder has no dates to order it by".to_string()))
    }
}
