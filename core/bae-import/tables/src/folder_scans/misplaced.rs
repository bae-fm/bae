//! Finds the entries that stand where they should not.

use crate::DbError;
use bae_import_base::folder_scanner::ScanItem;
use bae_import_base::CandidateKey;
use std::path::{Path, PathBuf};

/// How an entry stands where it should not: the item names another key than
/// the one it is stored at, another watched folder or a folder outside its
/// own, or reads files outside its watched folder.
pub(super) enum Misplaced {
    Key(CandidateKey),
    Root { root: PathBuf, folder: PathBuf },
    FilesOutside,
}

impl std::fmt::Display for Misplaced {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Key(key) => write!(f, "the item of {key}"),
            Self::Root { root, folder } => {
                write!(f, "{} under {}", coven::path_text(folder), coven::path_text(root))
            }
            Self::FilesOutside => f.write_str("files outside its watched folder"),
        }
    }
}

pub(super) fn misplaced(
    watched_folder_path: &Path,
    entry_key: &CandidateKey,
    item: &ScanItem,
) -> Option<Misplaced> {
    if &item.key() != entry_key {
        return Some(Misplaced::Key(item.key()));
    }
    let root = watched_folder_path;
    // A grouping's release is listed under its first member's watched folder
    // and may read folders under others; each release it takes in was checked
    // when stored.
    let grouped = match item {
        ScanItem::Discovered(candidate) | ScanItem::Valid(candidate) => {
            candidate.grouping.is_some()
        }
        ScanItem::Invalid(candidate) => candidate.grouping.is_some(),
    };
    let (item_root, item_path) = match item {
        ScanItem::Discovered(candidate) | ScanItem::Valid(candidate) => {
            (candidate.watched_folder_path.as_path(), candidate.path.as_path())
        }
        ScanItem::Invalid(candidate) => {
            (candidate.watched_folder_path.as_path(), candidate.path.as_path())
        }
    };
    if item_root.as_os_str() != watched_folder_path.as_os_str()
        || (!grouped && !item_path.starts_with(root))
    {
        return Some(Misplaced::Root {
            root: item_root.to_path_buf(),
            folder: item_path.to_path_buf(),
        });
    }
    if let (ScanItem::Discovered(candidate) | ScanItem::Valid(candidate), false) = (item, grouped) {
        if !candidate.file_root.starts_with(root)
            || candidate.files.parts.iter().any(|part| !part.folder.starts_with(root))
        {
            return Some(Misplaced::FilesOutside);
        }
    }
    None
}

/// The entry stored at `entry_key` under `watched_folder_path` belongs
/// there. A scan's write stores no other, so one that does not is a row no
/// writer produces.
pub(crate) fn stored_entry_belongs(
    watched_folder_path: &Path,
    entry_key: &CandidateKey,
    item: &ScanItem,
) -> Result<(), DbError> {
    match misplaced(watched_folder_path, entry_key, item) {
        None => Ok(()),
        Some(misplaced) => Err(DbError::Unreadable {
            what: format!(
                "folder scan entry {entry_key} under {}",
                coven::path_text(watched_folder_path)
            ),
            stored: misplaced.to_string(),
        }),
    }
}
