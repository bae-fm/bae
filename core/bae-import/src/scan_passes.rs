//! A pass over a watched root, as the coordinator (`crate::watching`)
//! starts it: the whole root read and reconciled against what is stored, the
//! folders under it whose contents changed read again, or one folder read as
//! a person decided; each stores what it read and announces what changed.

use crate::folder_scanner::{FolderEntry, ScanItem};
use crate::volume::{directory_modified_at, volume_kind};
use crate::watching::{FolderReadingRequest, FolderWatcher, RootPass};
use crate::ScanEvent;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::{debug, info, warn};

mod folder_reading;
mod scan_items;
mod scanning;

use folder_reading::{change_folder_reading, read_changed_folders};
pub(crate) use scan_items::found_releases;
#[cfg(any(test, feature = "test-utils"))]
pub(crate) use scan_items::scan_item_seed;
#[cfg(any(test, feature = "test-utils"))]
pub use scan_items::store_scan_item;
use scan_items::{announce_regrouped, announce_scan_write, store_scan_items};
#[cfg(test)]
use scanning::ScanEnded;
use scanning::{
    record_scan_failure, record_scan_unwatched, report_refused_scan_write, rescan_and_reconcile,
};

/// What the blocking folder walk returns when it read the tree: the mtimes of
/// the directories it visited when it could read all of them, and each
/// directory it could not watch, with the reason. A walk that could not read
/// the tree returns why. One of its threads panicking comes back as
/// `FolderScanError::Panicked`, the bug that error carries.
type FolderWalkOutcome = Result<WalkEnd, crate::folder_scanner::FolderScanError>;

/// See [`FolderWalkOutcome`].
struct WalkEnd {
    directory_mtimes: Option<Vec<(PathBuf, i64)>>,
    watch_failures: Vec<crate::WatchRefusal>,
}

/// Why a folder is not watched, for its status: the first directory that
/// could not be watched and the system's reason. `None` when every directory
/// is watched.
fn unwatched_reason(failures: &[crate::WatchRefusal]) -> Option<crate::WatchRefusal> {
    failures.first().cloned()
}

/// The walk on the blocking pool, which runs to its end even once its pass
/// stops waiting; its panic, or its threads', then goes to the crash
/// reporter.
type FolderWalk = coven::task::CompletingTask<FolderWalkOutcome>;

/// What a pass knows of its folder's files as it begins, from the `readings`
/// the store holds, with the entries they came in. A file the pass can't use
/// is told to `inputs`.
async fn file_reads(
    readings: crate::tables::StoredReadings,
    inputs: crate::left_out::FolderInputs,
    services: &crate::ImportServices,
) -> Result<(Vec<FolderEntry>, crate::folder_scanner::FileReads), crate::ImportError> {
    let (tags, files) = (services.file_tags.clone(), services.files.clone());
    Ok(services
        .diagnostics
        .blocking("take what earlier scans read", move || {
            readings.into_file_reads(tags, files, inputs)
        })
        .await??)
}

/// How many scan items the walk hands over before it waits on the store, and
/// so the most one write stores.
const SCAN_ITEMS_WAITING: usize = 8;

/// One pass running over a root: what stops it, and its task.
pub(crate) struct RootScanTask {
    cancellation: crate::folder_scanner::ScanCancellation,
    /// The pass, which says it ended on the completion channel even when it
    /// panics.
    task: bae_diagnostics::ReportedTask,
}

impl RootScanTask {
    pub(crate) fn new(
        cancellation: crate::folder_scanner::ScanCancellation,
        task: bae_diagnostics::ReportedTask,
    ) -> Self {
        Self { cancellation, task }
    }

    /// Ask the pass to stop; it stops at its next check.
    pub(crate) fn cancel(&self) {
        self.cancellation.cancel();
    }

    /// Wait for the pass's task to end, however it ended.
    pub(crate) async fn ended(self) {
        self.task.ended().await;
    }
}

/// One scan pass has ended: the root is free, and the wait for it ends. A
/// pass stores its own failure; what it carries is the failure the store
/// would not take, which the coordinator holds as the root's status.
pub(crate) struct RootScanCompletion {
    pub(crate) id: u64,
    pub(crate) path: PathBuf,
    pub(crate) unstored_failure: Option<crate::folder_scan_status::UnstoredScanFailure>,
}

/// Run one pass over the root at `path` as `name`, sending its completion on
/// `completion_tx` when `pass` ends, with the failure it answers with that
/// the store would not take. A pass that panics is reported, and its
/// completion is sent all the same, so the root is freed and its waiters are
/// answered.
fn spawn_pass(
    runtime: &tokio::runtime::Handle,
    name: &'static str,
    id: u64,
    path: PathBuf,
    diagnostics: &bae_diagnostics::Diagnostics,
    completion_tx: mpsc::UnboundedSender<RootScanCompletion>,
    pass: impl std::future::Future<Output = Option<crate::folder_scan_status::UnstoredScanFailure>>
        + Send
        + 'static,
) -> bae_diagnostics::ReportedTask {
    let panicked_tx = completion_tx.clone();
    let panicked_path = path.clone();
    diagnostics.spawn_reported(
        runtime,
        name,
        async move {
            let unstored_failure = pass.await;
            if completion_tx.send(RootScanCompletion { id, path, unstored_failure }).is_err() {
                debug!("folder scan coordinator ended before a pass completed");
            }
        },
        move |_| {
            let completion = RootScanCompletion { id, path: panicked_path, unstored_failure: None };
            if panicked_tx.send(completion).is_err() {
                debug!("folder scan coordinator ended before a panicked pass completed");
            }
        },
    )
}

/// Starts a pass on the runtime it is given.
pub(crate) type RootScanStarter = Arc<
    dyn Fn(
            &tokio::runtime::Handle,
            u64,
            PathBuf,
            RootPass,
            mpsc::UnboundedSender<RootScanCompletion>,
        ) -> RootScanTask
        + Send
        + Sync,
>;

/// What one folder scan runs on: the import service's dependencies and the
/// watcher the walk registers each directory with.
#[derive(Clone)]
pub(crate) struct ScanServices {
    services: crate::ImportServices,
    folder_watcher: Arc<FolderWatcher>,
    /// How many bytes of pictures a scan of a whole watched folder keeps
    /// before its walk waits.
    held_cover_bytes: usize,
}

impl ScanServices {
    pub(crate) fn new(services: crate::ImportServices, folder_watcher: Arc<FolderWatcher>) -> Self {
        Self { services, folder_watcher, held_cover_bytes: crate::folder_scanner::HELD_COVER_BYTES }
    }
}

/// Start one pass over the root at `path`: all of it, one folder decision, or
/// the folders whose contents changed.
pub(crate) fn spawn_root_pass(
    runtime: &tokio::runtime::Handle,
    id: u64,
    path: PathBuf,
    pass: RootPass,
    scan: ScanServices,
    completion_tx: mpsc::UnboundedSender<RootScanCompletion>,
) -> RootScanTask {
    match pass {
        RootPass::WholeRoot => spawn_root_scan(runtime, id, path, scan, completion_tx),
        RootPass::Decision(request) => {
            spawn_folder_reading(runtime, id, path, request, scan, completion_tx)
        }
        RootPass::Folders(folders) => {
            spawn_changed_folders(runtime, id, path, folders, scan, completion_tx)
        }
    }
}

/// Store one folder decision under `path` and answer whoever asked.
fn spawn_folder_reading(
    runtime: &tokio::runtime::Handle,
    id: u64,
    path: PathBuf,
    request: FolderReadingRequest,
    scan: ScanServices,
    completion_tx: mpsc::UnboundedSender<RootScanCompletion>,
) -> RootScanTask {
    let cancellation = crate::folder_scanner::ScanCancellation::new();
    let reading_cancellation = cancellation.clone();
    let diagnostics = scan.services.diagnostics.clone();
    let pass_path = path.clone();
    let task = spawn_pass(
        runtime,
        "store a folder decision",
        id,
        path,
        &diagnostics,
        completion_tx,
        async move {
            let path = pass_path;
            let target = request.target().clone();
            // A reading that panics answers its caller as one that failed.
            let result = bae_util::task_failure::caught(
                "store a folder decision",
                change_folder_reading(&path, &target, &scan, &reading_cancellation),
            )
            .await
            .unwrap_or_else(|bug| {
                Err(bae_util::task_failure::TaskFailed::Panicked(
                    scan.services.diagnostics.panicked(bug),
                )
                .into())
            });
            if let Err(error) = &result {
                warn!(
                    "folder decision for {} under {} was not stored: {error}",
                    target.0.relative_folder.text(),
                    path.display()
                );
            }
            request.answer(result);
            // A decision's failure goes to the person who asked; it stores
            // no status.
            None
        },
    );
    RootScanTask::new(cancellation, task)
}

/// Read again the folders under `path` whose contents changed.
fn spawn_changed_folders(
    runtime: &tokio::runtime::Handle,
    id: u64,
    path: PathBuf,
    folders: std::collections::BTreeSet<std::ffi::OsString>,
    scan: ScanServices,
    completion_tx: mpsc::UnboundedSender<RootScanCompletion>,
) -> RootScanTask {
    let cancellation = crate::folder_scanner::ScanCancellation::new();
    let reading_cancellation = cancellation.clone();
    let diagnostics = scan.services.diagnostics.clone();
    let pass_path = path.clone();
    let task = spawn_pass(
        runtime,
        "read changed folders again",
        id,
        path,
        &diagnostics,
        completion_tx,
        async move { read_changed_folders(&pass_path, &folders, &scan, &reading_cancellation).await },
    );
    RootScanTask::new(cancellation, task)
}

fn spawn_root_scan(
    runtime: &tokio::runtime::Handle,
    id: u64,
    path: PathBuf,
    scan: ScanServices,
    completion_tx: mpsc::UnboundedSender<RootScanCompletion>,
) -> RootScanTask {
    let cancellation = crate::folder_scanner::ScanCancellation::new();
    let scan_cancellation = cancellation.clone();
    let diagnostics = scan.services.diagnostics.clone();
    let pass_path = path.clone();
    let walk_runtime = runtime.clone();
    let task = spawn_pass(
        runtime,
        "scan a watched folder",
        id,
        path,
        &diagnostics,
        completion_tx,
        async move {
            if scan_cancellation.is_cancelled() {
                return None;
            }
            rescan_and_reconcile(&pass_path, &walk_runtime, &scan, &scan_cancellation)
                .await
                .unstored_failure()
        },
    );
    RootScanTask::new(cancellation, task)
}

#[cfg(test)]
#[path = "scan_passes_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "scan_passes/unimportable_audio_tests.rs"]
mod unimportable_audio_tests;
