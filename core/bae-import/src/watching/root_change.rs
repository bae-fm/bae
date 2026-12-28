//! What a change on disk under a watched root asks to have read again: the
//! changes a watch's events report, the roots they reach, and the folders
//! directly under a root they reach, or the whole root.

use crate::volume::{changed_directories, CutShort};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use tracing::{debug, warn};

/// The paths in one batch of events that report a change to the watched tree.
///
/// Linux's inotify backend reports every `open()`, including the scan's own
/// reads, so counting those as changes would make every scan schedule the next.
pub(super) fn changed_paths(events: &[notify::Event]) -> Vec<&Path> {
    events
        .iter()
        .filter(|event| reports_a_change(&event.kind))
        .flat_map(|event| event.paths.iter().map(PathBuf::as_path))
        .collect()
}

/// How many events in a batch count as changes, naming the first few; copying
/// an album is hundreds of events, and the first few name the cause.
pub(super) fn changed_events_summary(events: &[notify::Event]) -> String {
    const NAMED: usize = 6;
    let changes: Vec<&notify::Event> =
        events.iter().filter(|event| reports_a_change(&event.kind)).collect();
    let named: Vec<String> = changes
        .iter()
        .take(NAMED)
        .map(|event| {
            format!(
                "{:?} {}",
                event.kind,
                event
                    .paths
                    .iter()
                    .map(|path| path.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
        .collect();
    let ignored = events.len() - changes.len();
    let more = changes.len().saturating_sub(named.len());
    format!(
        "{} of {} events count as changes ({ignored} ignored){}{}",
        changes.len(),
        events.len(),
        if named.is_empty() { String::new() } else { format!(": {}", named.join("; ")) },
        if more > 0 { format!(" and {more} more") } else { String::new() }
    )
}

fn reports_a_change(kind: &notify::EventKind) -> bool {
    use notify::event::{AccessKind, AccessMode};
    match kind {
        // The close that ended a write is how a finished copy announces itself.
        notify::EventKind::Access(AccessKind::Close(AccessMode::Write)) => true,
        notify::EventKind::Access(_) => false,
        _ => true,
    }
}

/// `events` without those in which Windows' watch reports a folder's late
/// record ([`is_a_folders_late_record`]), on Windows; every event elsewhere.
///
/// Each is looked at on a blocking thread, since a network share can be slow to
/// answer. Should that panic, every event stands.
pub(super) async fn without_late_records(
    events: Vec<notify::Event>,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Vec<notify::Event> {
    if !cfg!(target_os = "windows") {
        return events;
    }
    let judged = events.clone();
    let kept = diagnostics
        .blocking("tell which reported folders changed", move || {
            judged
                .into_iter()
                .filter(|event| {
                    let late = is_a_folders_late_record(event);
                    if late {
                        debug!(
                            "a reading reports this, so it is no change: {:?} {:?}",
                            event.kind, event.paths
                        );
                    }
                    !late
                })
                .collect()
        })
        .await;
    match kept {
        Ok(kept) => kept,
        // Reported as it failed.
        Err(failed) => {
            debug!("{failed}; taking every event as a change");
            events
        }
    }
}

/// Whether `event` is `Modify(Any)` on a folder, which Windows' watch of a root
/// reports when something reads the folder.
///
/// NTFS keeps a copy of a folder's write time in its parent's listing, and
/// brings the copy up to date when something next opens the folder and closes
/// it. So the first reading of a folder written since it was last open reports
/// the folder, long after the write. Each file and folder that comes, goes, is
/// renamed or is written has an event of its own, and so has each file that a
/// change to a folder's permissions reaches.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: watches the person's watched folders, which coven does not own"
)]
fn is_a_folders_late_record(event: &notify::Event) -> bool {
    let notify::EventKind::Modify(notify::event::ModifyKind::Any) = event.kind else {
        return false;
    };
    let [path] = event.paths.as_slice() else {
        return false;
    };
    // A path that can't be looked at may be a change, so it is kept.
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_dir())
}

/// What a set of changed paths under one watched root asks to be read again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum RootChange {
    /// The root itself: something only a pass over all of it reads right.
    WholeRoot,
    /// These folders directly under the root, and nothing else. Empty when no
    /// change reaches anything a scan reads.
    Folders(std::collections::BTreeSet<std::ffi::OsString>),
}

/// [`root_change`] on a blocking thread: its stats can take as long as a
/// network mount does to answer, and the coordinator must not wait on that.
/// Stats that panic read the whole root.
pub(super) async fn root_change_of(
    root: &Path,
    changed: &[&Path],
    holds_its_own_release: bool,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> RootChange {
    let root = root.to_path_buf();
    let changed: Vec<PathBuf> = changed.iter().map(|path| path.to_path_buf()).collect();
    match diagnostics
        .blocking("read what changed under a watched folder", move || {
            let changed: Vec<&Path> = changed.iter().map(PathBuf::as_path).collect();
            root_change(&root, &changed, holds_its_own_release)
        })
        .await
    {
        Ok(change) => change,
        // Reported as it failed; the whole root is read again.
        Err(failed) => {
            debug!("{failed}; reading the whole root again");
            RootChange::WholeRoot
        }
    }
}

/// What `changed` (paths under `root`) asks to be read again.
///
/// A root is read one top-level folder at a time, so a change inside one reads
/// that folder again, and an entry that went away is read as a folder that is
/// now empty. The root is read whole when the root itself changed, an audio
/// file directly in it came or went, or it holds tracks of its own (whose
/// release takes in the audio-free folders beside them). Hidden entries are
/// skipped because the scan never lists them.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: watches the person's watched folders, which coven does not own"
)]
pub(super) fn root_change(
    root: &Path,
    changed: &[&Path],
    holds_its_own_release: bool,
) -> RootChange {
    let mut folders = std::collections::BTreeSet::new();
    for path in changed {
        let Ok(relative) = path.strip_prefix(root) else {
            continue;
        };
        let names: Vec<&std::ffi::OsStr> =
            relative.components().map(|component| component.as_os_str()).collect();
        if names.iter().any(|name| crate::folder_scanner::is_hidden_entry(name)) {
            continue;
        }
        let Some(first) = names.first() else {
            return RootChange::WholeRoot;
        };
        if holds_its_own_release {
            return RootChange::WholeRoot;
        }
        let entry = root.join(first);
        let folder = || first.to_os_string();
        match std::fs::symlink_metadata(&entry).map(|_| entry.is_dir()) {
            Ok(true) => {
                folders.insert(folder());
            }
            Ok(false) => {
                if crate::folder_scanner::is_audio_file(&entry) {
                    return RootChange::WholeRoot;
                }
            }
            Err(_) => {
                if names.len() == 1 && crate::folder_scanner::is_audio_file(&entry) {
                    return RootChange::WholeRoot;
                }
                folders.insert(folder());
            }
        }
    }
    RootChange::Folders(folders)
}

/// The paths the directory-mtime check of a network root found changed, in the
/// form a filesystem event gives them, or `None` when the root has to be walked.
/// [`CutShort`] when `stop` was cancelled before the recorded directories were
/// read.
///
/// When the root's own mtime moved, the folders that came or went are found by
/// listing it against the record, and a root with audio directly in it names
/// itself, since the record cannot tell which of its files moved.
///
/// Listing the root holds it open, which takes a place of `lease` meanwhile.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: watches the person's watched folders, which coven does not own"
)]
pub(super) fn network_changes(
    root: &Path,
    recorded: &[(PathBuf, i64)],
    lease: &coven::FileLease,
    stop: &tokio_util::sync::CancellationToken,
) -> Result<Option<Vec<PathBuf>>, CutShort> {
    let Some(moved) = changed_directories(recorded, stop)? else {
        return Ok(None);
    };
    let mut changes = Vec::new();
    for directory in moved {
        if directory != root {
            changes.push(directory);
            continue;
        }
        let _place = lease.place_blocking();
        let listing = match std::fs::read_dir(root) {
            Ok(listing) => listing,
            Err(error) => {
                warn!(
                    "can't list {} against what the last scan saw, so it is walked: {error}",
                    root.display()
                );
                return Ok(None);
            }
        };
        let mut present = HashSet::new();
        for entry in listing {
            let path = match entry {
                Ok(entry) => entry.path(),
                Err(error) => {
                    warn!(
                        "can't read an entry of {} against what the last scan saw, so it is walked: {error}",
                        root.display()
                    );
                    return Ok(None);
                }
            };
            if path.is_dir() {
                present.insert(path);
            } else if crate::folder_scanner::is_audio_file(&path) {
                changes.push(root.to_path_buf());
            }
        }
        let known: HashSet<PathBuf> = recorded
            .iter()
            .map(|(path, _)| path.clone())
            .filter(|path| path.parent() == Some(root))
            .collect();
        changes.extend(present.symmetric_difference(&known).cloned());
    }
    Ok(Some(changes))
}

/// The watched roots that contain at least one of the `changed` paths, in
/// `roots` order and without duplicates.
pub(super) fn affected_roots(changed: &[&Path], roots: &[PathBuf]) -> Vec<PathBuf> {
    roots.iter().filter(|root| changed.iter().any(|path| path.starts_with(root))).cloned().collect()
}

pub(super) fn roots_for_watch_error(error_paths: &[PathBuf], roots: &[PathBuf]) -> Vec<PathBuf> {
    let paths: Vec<&Path> = error_paths.iter().map(PathBuf::as_path).collect();
    let affected = affected_roots(&paths, roots);
    if affected.is_empty() {
        roots.to_vec()
    } else {
        affected
    }
}

#[cfg(test)]
#[path = "root_change_tests.rs"]
mod tests;
