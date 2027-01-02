//! How far the scans of whole watched folders have got, counted in the folders
//! directly under each watched root: what a scan's ring and line show. A count
//! moves many times a second, so no table stores it, and the apps follow it on
//! a stream.
//!
//! The coordinator says which roots it holds as scanning, from a pass being
//! owed to the last one ending, and the sum covers the roots that have scanned
//! since it held none. A root whose pass read it stays in the sum until then,
//! so the sum does not fall as one of its roots ends. A pass that ends any
//! other way takes its root's count out, and so does holding the root as
//! scanning again, whose next pass counts it from the beginning.

use std::collections::{HashMap, HashSet};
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

#[derive(Default)]
struct Counted {
    /// The roots the coordinator holds as scanning.
    scanning: HashSet<PathBuf>,
    /// Each root in the sum; `None` until its pass lists it.
    roots: HashMap<PathBuf, Option<FolderCount>>,
}

/// Keeps the count of each whole-folder pass.
#[derive(Clone)]
pub(crate) struct ScanCounter {
    counted: Arc<watch::Sender<Counted>>,
    /// Whether the coordinator holds a root as scanning.
    running: Arc<watch::Sender<bool>>,
}

impl ScanCounter {
    pub(crate) fn new() -> Self {
        Self {
            counted: Arc::new(watch::Sender::new(Counted::default())),
            running: Arc::new(watch::Sender::new(false)),
        }
    }

    /// The coordinator holds `root` as scanning. A root it did not hold before
    /// leaves the sum, to be counted again, and the first root after it held none
    /// starts the sum again.
    pub(crate) fn hold(&self, root: &Path) {
        self.counted.send_if_modified(|counted| {
            let before = counted.roots.len();
            if counted.scanning.is_empty() {
                counted.roots.clear();
            }
            if counted.scanning.insert(root.to_path_buf()) {
                counted.roots.remove(root);
            }
            counted.roots.len() != before
        });
        self.say_whether_running();
    }

    /// The coordinator holds `root` as scanning no more.
    pub(crate) fn release(&self, root: &Path) {
        self.counted.send_if_modified(|counted| {
            counted.scanning.remove(root);
            false
        });
        self.say_whether_running();
    }

    fn say_whether_running(&self) {
        self.running.send_if_modified(|held| {
            let running = !self.counted.borrow().scanning.is_empty();
            std::mem::replace(held, running) != running
        });
    }

    /// Count a pass over `root` from now on.
    pub(crate) fn begin(&self, root: &Path) -> PassCount {
        self.counted.send_modify(|counted| {
            counted.roots.insert(root.to_path_buf(), None);
        });
        PassCount { counted: self.counted.clone(), root: root.to_path_buf(), read_the_root: false }
    }

    /// Whether a scan of a watched folder runs, now and as that changes.
    pub(crate) fn watch_running(&self) -> ScansRunningWatch {
        ScansRunningWatch(self.running.subscribe())
    }

    /// The counts, now and as they move.
    pub(crate) fn watch(&self) -> ScanCountsWatch {
        ScanCountsWatch(self.counted.subscribe())
    }
}

/// Whether a scan of a watched folder runs, as that changes.
#[derive(Clone)]
pub struct ScansRunningWatch(watch::Receiver<bool>);

impl ScansRunningWatch {
    /// The watch of a test that scans nothing.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn of_no_scans() -> Self {
        ScanCounter::new().watch_running()
    }

    /// Whether a scan runs now.
    pub(crate) fn is_running(&self) -> bool {
        *self.0.borrow()
    }

    /// Wait until a scan runs, or with `running` off until none does; `false`
    /// once the counter is gone and will say so no more.
    pub(crate) async fn until(&mut self, running: bool) -> bool {
        self.0.wait_for(|held| *held == running).await.is_ok()
    }
}

/// One pass's count of its root. Dropped before [`Self::finished`], as when the
/// pass fails or is cancelled, it takes the root's count out of the sum.
pub(crate) struct PassCount {
    counted: Arc<watch::Sender<Counted>>,
    root: PathBuf,
    read_the_root: bool,
}

impl PassCount {
    /// The pass listed its root, which has `folders` folders directly under it.
    pub(crate) fn listed(&self, folders: usize) {
        let listed = u32::try_from(folders).expect("a root's folder count fits u32");
        self.change(|folders| *folders = Some(FolderCount { read: 0, listed }));
    }

    /// The pass read `folders` more of the folders it listed.
    pub(crate) fn read(&self, folders: u32) {
        if folders == 0 {
            return;
        }
        self.change(|count| {
            let count = count.as_mut().expect("a pass lists its root before it reads it");
            count.read += folders;
        });
    }

    /// The pass read its root, whose count stays in the sum.
    pub(crate) fn finished(mut self) {
        self.read_the_root = true;
    }

    fn change(&self, change: impl FnOnce(&mut Option<FolderCount>)) {
        self.counted.send_modify(|counted| {
            change(
                counted.roots.get_mut(&self.root).expect("a root's count is its running pass's"),
            );
        });
    }
}

impl Drop for PassCount {
    fn drop(&mut self) {
        if !self.read_the_root {
            self.counted.send_if_modified(|counted| counted.roots.remove(&self.root).is_some());
        }
    }
}

/// The counts, now and as they move, from the counter that made it.
pub struct ScanCountsWatch(watch::Receiver<Counted>);

impl ScanCountsWatch {
    /// The counts now; the value seen from here on.
    pub fn counts(&mut self) -> ScanCounts {
        let counted = self.0.borrow_and_update();
        let mut counts = ScanCounts::default();
        let mut total = FolderCount { read: 0, listed: 0 };
        for (root, folders) in &counted.roots {
            let Some(folders) = *folders else {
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
