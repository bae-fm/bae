//! Each watched folder's scan status: scanning, complete, failed, or
//! read but not watched, each with whether the folder is on a network
//! volume.
//!
//! The statuses' view (`folder_scan_status`) puts each folder's stored scan
//! beside the state the folder scan coordinator keeps for the folder that no
//! scan stores: whether a pass is reading it, and a failure the scan could
//! not store. The coordinator writes those rows in the step that changes
//! them, and the import service empties them as the library opens, so a
//! folder never shows as scanning with nothing scanning it. How many folders
//! a scan has stored changes each time the scan stores one, so a screen reads
//! that count on a query of its own, and when a scan stores a folder, coven
//! runs only that query again.

use bae_diagnostics::{kind_only_error, UiError};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::{CandidateKey, RelativeFolder, WatchedPathError};

/// Why reading one folder of a watched folder again was refused. Nothing of
/// it was written.
#[derive(Debug, thiserror::Error)]
pub enum FolderRereadRefusal {
    /// The watched folder holds no reading to change: it was never read, or
    /// it was removed.
    #[error("{} has not been read, so none of its folders can be read again", coven::path_text(.0))]
    NeverRead(PathBuf),
    /// The watched folder's entries were written after the reading of the
    /// folder began.
    #[error(
        "{} changed while it was being read again: the root's entries were written after \
         the reading began",
        coven::path_text(.0)
    )]
    RootMoved(PathBuf),
    /// The reading names no one folder directly under its watched folder.
    #[error(
        "{} is not a folder directly under {}",
        coven::path_text(folder),
        coven::path_text(root)
    )]
    NotDirectlyUnder { folder: PathBuf, root: PathBuf },
    /// A decision the reading carries is about a folder outside the one read.
    #[error("folder release decision for {decision} is outside {}", coven::path_text(folder))]
    DecisionOutside { decision: String, folder: PathBuf },
    /// An entry the reading yields lies outside the folder read.
    #[error(
        "folder scan entry at {} is outside {}",
        coven::path_text(entry),
        coven::path_text(folder)
    )]
    EntryOutside { entry: PathBuf, folder: PathBuf },
}

kind_only_error!(FolderRereadRefusal {
    NeverRead,
    RootMoved,
    NotDirectlyUnder,
    DecisionOutside,
    EntryOutside,
});

/// Why a scan's write stored nothing: the entry stored at this key changed
/// after the read that found it to be the item written over it, so the item
/// was not seeded. Seeding it again and storing the write again stores it.
#[derive(Debug, thiserror::Error)]
#[error("the entry stored for {0} changed after it was read")]
pub struct ScanEntryMoved(pub CandidateKey);

kind_only_error!(name ScanEntryMoved);

#[derive(Debug, Clone, PartialEq)]
pub struct WatchedFolderScanStatus {
    pub folder: crate::WatchedFolder,
    pub status: FolderScanStatus,
}

/// A watched folder's scan status. Each status but `NotScanned` holds whether
/// the folder lives on a volume served over the network, from the volume
/// its scan found it on. That changes how the folder is watched: a
/// filesystem watch on such a volume reports only what this machine does to
/// it, so the folder is checked on a schedule as well. The list says so,
/// because "I added an album on the server and bae has not noticed" is
/// otherwise a mystery.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderScanStatus {
    /// No scan has opened a generation for the folder yet, and the folder
    /// scan coordinator holds no failure for it, so bae has not asked which
    /// volume the folder is on.
    NotScanned,
    Scanning {
        on_network_volume: bool,
    },
    Complete {
        on_network_volume: bool,
    },
    Failed {
        error: UiError,
        on_network_volume: bool,
    },
    /// The folder was read in full, and a directory in it could not be
    /// watched, for this reason: a change there reaches bae only when the
    /// folder is read again.
    NotWatched {
        reason: UnwatchedReason,
        on_network_volume: bool,
    },
}

/// The directory and error a failed watch reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatchRefusal {
    /// The first directory that could not be watched, by its absolute path.
    pub directory: PathBuf,
    pub cause: UnwatchedCause,
    /// What the system said, untranslated.
    pub message: String,
}

impl WatchRefusal {
    pub fn relative_to(&self, root: &Path) -> Result<RelativeFolder, WatchedPathError> {
        crate::watched_path::candidate_relative_path(root, &self.directory)
    }
}

impl std::fmt::Display for WatchRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "failed to watch {}: {}", self.directory.display(), self.message)
    }
}

/// Why the scan could not watch a directory under its root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnwatchedReason {
    refusal: WatchRefusal,
    shown_directory: String,
}

impl UnwatchedReason {
    /// Name the directory from the watched folder down, such as
    /// `Downloads/Albums/2024`. A volume root has no name, so show the
    /// directory's absolute path in that case.
    pub fn of(root: &Path, refusal: WatchRefusal) -> Result<Self, WatchedPathError> {
        let relative = refusal.relative_to(root)?;
        let shown_directory = match root.file_name() {
            Some(name) => crate::folder_scanner::relative_path_string(
                &crate::watched_path::folder_below(Path::new(name), &relative),
            ),
            None => coven::path_text(&refusal.directory),
        };
        Ok(Self { refusal, shown_directory })
    }

    #[cfg(any(test, feature = "test-utils"))]
    pub fn message(&self) -> &str {
        &self.refusal.message
    }

    pub fn into_parts(self) -> (String, WatchRefusal) {
        (self.shown_directory, self.refusal)
    }
}

/// What kept a directory from being watched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnwatchedCause {
    /// The system's limit on watched directories is reached.
    LimitReached,
    /// The system refused the watch for another reason.
    Refused,
}

/// One watched root's scan as its table row stores it.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredRootScan {
    pub watched_folder_path: PathBuf,
    /// The folder's current scan generation, `None` while no scan has opened
    /// one.
    pub last_scan: Option<StoredScan>,
}

/// A watched folder's current scan generation as its row stores it.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredScan {
    pub outcome: StoredScanOutcome,
    /// Whether the volume the scan began on is served over the network.
    pub on_network_volume: bool,
}

/// What the root's current scan generation stored of how it ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoredScanOutcome {
    /// Nothing: the scan is under way, or it ended without storing what
    /// became of it.
    Unfinished,
    Complete,
    Failed {
        error: UiError,
    },
    /// The scan read the whole tree, and bae could not watch a directory in
    /// it.
    NotWatched {
        reason: UnwatchedReason,
    },
}

/// The state the folder scan coordinator keeps for one root's scan that no
/// scan stores. The coordinator writes each root's held state to
/// `folder_scan_held` in the step that changes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeldRootScan {
    /// A whole-root pass is reading the root, the coordinator will start one
    /// once the running pass ends, or a removal holds the root: its scan is
    /// not over.
    Running,
    /// The root's last pass failed, and its scan could not store the
    /// failure. Cleared when the root's next pass starts.
    UnstoredFailure(UnstoredScanFailure),
}

/// A pass's failure its scan could not store, with the volume the pass found
/// the folder on: a folder whose first scan could not open its generation
/// has no stored volume to show beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnstoredScanFailure {
    pub error: UiError,
    pub volume: crate::VolumeKind,
}

/// Every root the coordinator holds something of, by path.
pub type HeldRootScans = BTreeMap<PathBuf, HeldRootScan>;
