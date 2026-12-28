//! How far the scans of whole watched folders have got, counted in the folders
//! directly under each watched root: what a scan's ring and line show. A count
//! moves many times a second, so no table stores it, and the apps follow it on
//! a stream.
//!
//! The sum covers the roots that have scanned since none was scanning. A root
//! whose pass read it stays in the sum until then, so the sum does not fall as
//! one of its roots ends. A pass that ends any other way takes its root's
//! count out, and a root's next pass counts it from the beginning.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::watch;

/// How many of the folders directly under a watched root its scan has read, of
/// those it listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FolderCount {
    pub read: u32,
    pub listed: u32,
}

impl FolderCount {
    /// The share of the listed folders that are read, from 0 to 1. A count
    /// the counts give lists at least one folder.
    pub fn share(self) -> f64 {
        f64::from(self.read) / f64::from(self.listed)
    }
}

/// The counts as they stand.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScanCounts {
    /// Each root in the sum that has listed at least one folder.
    pub roots: HashMap<PathBuf, FolderCount>,
    /// Their sum; `None` while it counts no folder.
    pub total: Option<FolderCount>,
}

/// One root in the sum.
struct CountedRoot {
    /// `None` until the pass lists the root.
    folders: Option<FolderCount>,
    /// Whether the root's pass is still reading it.
    reading: bool,
}

type CountedRoots = HashMap<PathBuf, CountedRoot>;

/// Keeps the count of each whole-folder pass.
#[derive(Clone)]
pub(crate) struct ScanCounter {
    roots: Arc<watch::Sender<CountedRoots>>,
}

impl ScanCounter {
    pub(crate) fn new() -> Self {
        Self { roots: Arc::new(watch::Sender::new(HashMap::new())) }
    }

    /// Count a pass over `root` from now on. When no pass is reading, the sum
    /// starts again with this root.
    pub(crate) fn begin(&self, root: &Path) -> PassCount {
        self.roots.send_modify(|roots| {
            if !roots.values().any(|counted| counted.reading) {
                roots.clear();
            }
            roots.insert(root.to_path_buf(), CountedRoot { folders: None, reading: true });
        });
        PassCount { roots: self.roots.clone(), root: root.to_path_buf(), read_the_root: false }
    }

    /// The counts, now and as they move.
    pub(crate) fn watch(&self) -> ScanCountsWatch {
        ScanCountsWatch(self.roots.subscribe())
    }
}

/// One pass's count of its root. Dropped before [`Self::finished`], as when the
/// pass fails or is cancelled, it takes the root's count out of the sum.
pub(crate) struct PassCount {
    roots: Arc<watch::Sender<CountedRoots>>,
    root: PathBuf,
    read_the_root: bool,
}

impl PassCount {
    /// The pass listed its root, which has `folders` folders directly under it.
    pub(crate) fn listed(&self, folders: usize) {
        let listed = u32::try_from(folders).expect("a root's folder count fits u32");
        self.change(|counted| counted.folders = Some(FolderCount { read: 0, listed }));
    }

    /// The pass read `folders` more of the folders it listed.
    pub(crate) fn read(&self, folders: u32) {
        if folders == 0 {
            return;
        }
        self.change(|counted| {
            let count = counted.folders.as_mut().expect("a pass lists its root before it reads it");
            count.read += folders;
        });
    }

    /// The pass read its root, whose count stays in the sum until no pass is
    /// reading.
    pub(crate) fn finished(mut self) {
        self.change(|counted| counted.reading = false);
        self.read_the_root = true;
    }

    fn change(&self, change: impl FnOnce(&mut CountedRoot)) {
        self.roots.send_modify(|roots| {
            change(roots.get_mut(&self.root).expect("a root's count is its running pass's"));
        });
    }
}

impl Drop for PassCount {
    fn drop(&mut self) {
        if !self.read_the_root {
            self.roots.send_modify(|roots| {
                roots.remove(&self.root);
            });
        }
    }
}

/// The counts, now and as they move, from the counter that made it.
pub struct ScanCountsWatch(watch::Receiver<CountedRoots>);

impl ScanCountsWatch {
    /// The counts now; the value seen from here on.
    pub fn counts(&mut self) -> ScanCounts {
        let counted = self.0.borrow_and_update();
        let mut counts = ScanCounts::default();
        let mut total = FolderCount { read: 0, listed: 0 };
        for (root, counted) in counted.iter() {
            let Some(folders) = counted.folders else {
                continue;
            };
            if folders.listed == 0 {
                continue;
            }
            total.read += folders.read;
            total.listed += folders.listed;
            counts.roots.insert(root.clone(), folders);
        }
        counts.total = (total.listed > 0).then_some(total);
        counts
    }

    /// Wait until the counts move; an error once the counter is gone.
    pub async fn changed(&mut self) -> Result<(), watch::error::RecvError> {
        self.0.changed().await
    }
}

#[cfg(test)]
#[path = "scan_counts_tests.rs"]
mod tests;
