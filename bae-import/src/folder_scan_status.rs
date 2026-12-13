//! Each watched folder's scan status: scanning, complete, failed, or
//! read but not watched, each with whether the folder is on a network
//! volume; whether bae is scanning any folder, for the list's chrome; and
//! the problems whose alert the app has not raised yet.
//!
//! One live query reads it all (`folder_scans/progress.sql`). The query puts
//! each folder's stored scan beside the state the folder scan coordinator
//! keeps for the folder that no scan stores: whether a pass is reading it,
//! and a failure the scan could not store. The coordinator writes those rows
//! in the step that changes them, and the import service empties them as the
//! library opens, so a folder never shows as scanning with nothing scanning
//! it. How many folders a scan has stored changes each time the scan stores
//! one, so a live query of its own lists the folders bae is scanning with
//! that count, and when a scan stores a folder, coven runs only that query
//! again.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::{RelativeFolder, WatchedPathError};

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
        error: String,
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
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct WatchRefusal {
    /// The first directory that could not be watched, by its absolute path.
    pub directory: PathBuf,
    pub cause: UnwatchedCause,
    /// What the system said, untranslated.
    pub message: String,
}

impl WatchRefusal {
    pub(crate) fn relative_to(&self, root: &Path) -> Result<RelativeFolder, WatchedPathError> {
        crate::tables::watched_path::candidate_relative_path(root, &self.directory)
    }
}

impl std::fmt::Display for WatchRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "failed to watch {}: {}", self.directory.display(), self.message)
    }
}

/// Why the scan could not watch a directory under its root.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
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
                &crate::tables::watched_path::folder_below(Path::new(name), &relative),
            ),
            None => coven::path_text(&refusal.directory),
        };
        Ok(Self { refusal, shown_directory })
    }

    pub(crate) fn message(&self) -> &str {
        &self.refusal.message
    }

    pub fn into_parts(self) -> (String, WatchRefusal) {
        (self.shown_directory, self.refusal)
    }
}

/// What kept a directory from being watched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum UnwatchedCause {
    /// The system's limit on watched directories is reached.
    LimitReached,
    /// The system refused the watch for another reason.
    Refused,
}

/// Each watched folder's scan status, for the chrome around the list.
///
/// Read apart from the list, by its own live query, and sent on its own
/// subscription: a scan re-confirms every folder it walks by moving its row
/// to the scan's generation, which moves the found count and nothing the list
/// shows. This query does not read the found count: the scanning folders'
/// own query reads it ([`ScanningFolder`]), so the writes that change it do
/// not run this query again.
#[derive(Debug, Clone, PartialEq)]
pub struct FolderScanProgress {
    /// Every watched root, in watched-folder order.
    pub statuses: Vec<WatchedFolderScanStatus>,
    /// Whether any root's last scan failed or left it not watched.
    pub has_problem: bool,
    /// Whether bae is scanning any root, for the filter bar's scan
    /// indicator.
    pub scanning: bool,
    /// Each root's problem that is not among the alerts the request says
    /// the app raised, in watched-folder order.
    pub alerts: Vec<FolderScanAlert>,
}

/// The problems the app raised an alert for while it runs, which the folder
/// scans' query takes in its request: the query lists an alert for each
/// problem not among them.
pub type RaisedScanAlerts = std::collections::BTreeSet<FolderScanAlert>;

/// A watched folder's problem, which the app raises an alert for once.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct FolderScanAlert {
    pub folder: crate::WatchedFolder,
    pub problem: FolderScanProblem,
}

/// What is wrong with a watched folder.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum FolderScanProblem {
    /// The folder's scan failed, for this error, untranslated.
    Failed { error: String },
    /// The scan read the whole folder, and bae could not watch a directory
    /// in it.
    NotWatched { reason: UnwatchedReason },
}

/// A root bae is scanning, with how many folders its scan has stored so far,
/// in watched-folder order, as the scan indicator lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct ScanningFolder {
    pub folder: crate::WatchedFolder,
    /// How many folders the scan has stored so far.
    pub found: u64,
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
        error: String,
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
pub(crate) enum HeldRootScan {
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
pub(crate) struct UnstoredScanFailure {
    pub(crate) error: String,
    pub(crate) volume: crate::VolumeKind,
}

/// Every root the coordinator holds something of, by path.
pub(crate) type HeldRootScans = BTreeMap<PathBuf, HeldRootScan>;
