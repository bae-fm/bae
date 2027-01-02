//! Where each watched folder's scan stands: each folder's status from its
//! stored scan and what the folder scan coordinator holds of it, which a
//! screen reads through [`WatchedScanStatus`]. Also the coordinator's writes
//! of what it holds.

#[cfg(test)]
use super::test_reads::{scanning_folders_of, TestScanningFoldersParams};
use super::*;
use crate::import_state::error_of;
use bae_diagnostics::{category_column, UiError};
use bae_import_base::folder_scan_status::{
    FolderScanStatus, HeldRootScan, HeldRootScans, StoredRootScan, StoredScan, StoredScanOutcome,
    WatchedFolderScanStatus,
};
use std::path::PathBuf;

// Each watched folder's status, with the `position` the folders are listed in.
coven::fragment!(
    WatchedScanStatus {
        watched_folder_path: Vec<u8>,
        status: String,
        detail: Option<String>,
        category: Option<String>,
        unwatched_directory: Option<Vec<u8>>,
        unwatched_cause: Option<String>,
        volume: Option<String>,
        position: sql
    },
    r#"
    SELECT folder.position, folder.watched_folder_path, folder.status, folder.detail,
           folder.category, folder.unwatched_directory, folder.unwatched_cause, folder.volume
    FROM folder_scan_status AS folder
"#
);

// Each watched folder's status, in the order the folders are listed (their
// `position`, by its index).
coven::read!(
    FolderScanStatuses,
    r#"
    SELECT shown.*
    FROM @crate::folder_scans::progress::WatchedScanStatus AS shown
    ORDER BY shown.position
"#
);

/// A folder's status from the view's `status`, `detail`, `category` and
/// `volume`.
fn folder_scan_status(
    watched_folder_path: &std::path::Path,
    status: String,
    detail: Option<String>,
    category: Option<String>,
    unwatched: Option<(std::path::PathBuf, String)>,
    volume: Option<String>,
) -> Result<FolderScanStatus, DbError> {
    let on_network_volume = volume
        .as_deref()
        .map(|volume| {
            Ok::<_, DbError>(
                super::columns::volume_of(volume)? == bae_import_base::VolumeKind::Network,
            )
        })
        .transpose()?;
    Ok(match (status.as_str(), detail, category, unwatched, on_network_volume) {
        ("not_scanned", None, None, None, None) => FolderScanStatus::NotScanned,
        ("scanning", None, None, None, Some(on_network_volume)) => {
            FolderScanStatus::Scanning { on_network_volume }
        }
        ("complete", None, None, None, Some(on_network_volume)) => {
            FolderScanStatus::Complete { on_network_volume }
        }
        ("failed", Some(detail), Some(category), None, Some(on_network_volume)) => {
            let error = error_of(detail, &category, "folder_scan_status.category")?;
            FolderScanStatus::Failed { error, on_network_volume }
        }
        ("unwatched", Some(message), None, Some((directory, cause)), Some(on_network_volume)) => {
            FolderScanStatus::NotWatched {
                reason: super::columns::unwatched_reason_of(
                    watched_folder_path,
                    message,
                    directory,
                    &cause,
                )?,
                on_network_volume,
            }
        }
        stored => {
            return Err(DbError::unreadable(
                format!("folder_scan_status of {}", coven::path_text(watched_folder_path)),
                stored,
            ))
        }
    })
}

/// Each watched folder's status, in the order the folders are listed.
fn folder_scan_statuses_of(
    rows: Vec<FolderScanStatusesRow>,
) -> Result<Vec<WatchedFolderScanStatus>, DbError> {
    rows.into_iter()
        .map(|row| {
            let shown = row.shown;
            stored_scan_status(
                shown.watched_folder_path,
                shown.status,
                shown.detail,
                shown.category,
                shown.unwatched_directory,
                shown.unwatched_cause,
                shown.volume,
            )
        })
        .collect()
}

/// A watched folder's status from the columns of its [`WatchedScanStatus`]
/// row.
pub fn stored_scan_status(
    watched_folder_path: Vec<u8>,
    status: String,
    detail: Option<String>,
    category: Option<String>,
    unwatched_directory: Option<Vec<u8>>,
    unwatched_cause: Option<String>,
    volume: Option<String>,
) -> Result<WatchedFolderScanStatus, DbError> {
    let watched_folder_path = path_column::decode(watched_folder_path)?;
    let directory = unwatched_directory.map(path_column::decode).transpose()?;
    let status = folder_scan_status(
        &watched_folder_path,
        status,
        detail,
        category,
        directory.zip(unwatched_cause),
        volume,
    )?;
    let folder = bae_import_base::WatchedFolder::from_path(watched_folder_path);
    Ok(WatchedFolderScanStatus { status, folder })
}

coven::write!(
    HoldRootScan(
        watched_folder_path: Vec<u8>,
        state: &'static str,
        error: Option<&'p str>,
        category: Option<String>,
        volume: Option<&'static str>,
    ),
    r#"
    INSERT INTO folder_scan_held (watched_folder_path, state, error, category, volume)
    VALUES (:watched_folder_path, :state, :error, :category, :volume)
    ON CONFLICT (watched_folder_path) DO UPDATE SET
        state = excluded.state, error = excluded.error, category = excluded.category,
        volume = excluded.volume
    WHERE state IS NOT excluded.state OR error IS NOT excluded.error
        OR category IS NOT excluded.category OR volume IS NOT excluded.volume
"#
);

coven::write!(
    ReleaseRootScan(watched_folder_path: Vec<u8>),
    r#"DELETE FROM folder_scan_held WHERE watched_folder_path = :watched_folder_path"#
);

coven::write!(ClearHeldRootScans, r#"DELETE FROM folder_scan_held"#);

/// Store `held` as the one row of `watched_folder_path`, leaving a row that
/// already says it unwritten.
fn hold_root_scan_on(
    sql: &WriteContext<'_>,
    watched_folder_path: &std::path::Path,
    held: &HeldRootScan,
) -> Result<(), DbError> {
    let (state, error, category, volume) = match held {
        HeldRootScan::Running => ("running", None, None, None),
        HeldRootScan::UnstoredFailure(failure) => {
            let UiError::Diagnostic { category, detail, fields: _ } = &failure.error;
            (
                "failed",
                Some(detail.as_str()),
                Some(category_column(category.clone())),
                Some(super::columns::volume_text(failure.volume)),
            )
        }
    };
    sql.run(&HoldRootScanParams {
        watched_folder_path: coven::path_bytes(watched_folder_path),
        state,
        error,
        category,
        volume,
    })?;
    Ok(())
}

// What the folder scan coordinator holds of each root's scan.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    HeldRootScanRows {
        watched_folder_path: Vec<u8>,
        state: String,
        error: Option<String>,
        category: Option<String>,
        volume: Option<String>
    },
    r#"
    SELECT held.watched_folder_path, held.state, held.error, held.category, held.volume
    FROM folder_scan_held AS held
"#
);

/// What the folder scan coordinator holds of each root's scan, as its rows
/// hold it.
#[cfg(any(test, feature = "test-utils"))]
pub fn held_root_scans_of(rows: Vec<HeldRootScanRowsRow>) -> Result<HeldRootScans, DbError> {
    let rows = rows
        .into_iter()
        .map(|row| Ok((path_column::decode(row.watched_folder_path.clone())?, row)))
        .collect::<Result<Vec<_>, DbError>>()?;
    let mut held = HeldRootScans::new();
    for (path, row) in rows {
        let root = match (row.state.as_str(), row.error, row.category, row.volume) {
            ("running", None, None, None) => HeldRootScan::Running,
            ("failed", Some(error), Some(category), Some(volume)) => HeldRootScan::UnstoredFailure(
                bae_import_base::folder_scan_status::UnstoredScanFailure {
                    error: error_of(error, &category, "folder_scan_held.category")?,
                    volume: super::columns::volume_of(&volume)?,
                },
            ),
            stored => return Err(DbError::unreadable("folder_scan_held", stored)),
        };
        held.insert(path, root);
    }
    Ok(held)
}

// Every watched folder, in the order the folders are listed (their
// `position`, by its index), with its scan root when a scan has opened one
// A scan root is always a watched folder: deleting the folder deletes its
// root. `volume` is never NULL on a root, so a NULL one is a folder with
// none.
coven::read!(
    StoredFolderScans,
    r#"
    SELECT watched.*, roots.status, roots.detail, roots.category, roots.unwatched_directory,
        roots.unwatched_cause, roots.volume
    FROM @crate::watched_folders::fragments::WatchedFolderRows AS watched
    LEFT JOIN folder_scan_roots AS roots ON roots.watched_folder_path = watched.watched_path
    ORDER BY watched.position
"#
);

fn load_stored_folder_scans_on(sql: &ReadContext<'_>) -> Result<Vec<StoredRootScan>, DbError> {
    let mut scans = Vec::new();
    for row in bae_store::statement_rows(sql, &StoredFolderScansParams {})? {
        let watched_folder_path = path_column::decode(row.watched.watched_path)?;
        let last_scan = match row.volume {
            None => None,
            Some(volume) => Some(StoredScan {
                outcome: stored_outcome(
                    &watched_folder_path,
                    row.status,
                    row.detail,
                    row.category,
                    row.unwatched_directory
                        .map(path_column::decode)
                        .transpose()?
                        .zip(row.unwatched_cause),
                )?,
                on_network_volume: super::columns::volume_of(&volume)?
                    == bae_import_base::VolumeKind::Network,
            }),
        };
        scans.push(StoredRootScan { watched_folder_path, last_scan });
    }
    Ok(scans)
}

/// How a root's current generation ended, from its row: `status`, `detail`
/// and `category`.
pub(super) fn stored_outcome(
    watched_folder_path: &std::path::Path,
    status: Option<String>,
    detail: Option<String>,
    category: Option<String>,
    unwatched: Option<(std::path::PathBuf, String)>,
) -> Result<StoredScanOutcome, DbError> {
    Ok(match (status.as_deref(), detail, category, unwatched) {
        (None, None, None, None) => StoredScanOutcome::Unfinished,
        (Some("complete"), None, None, None) => StoredScanOutcome::Complete,
        (Some("failed"), Some(detail), Some(category), None) => StoredScanOutcome::Failed {
            error: error_of(detail, &category, "folder_scan_roots.category")?,
        },
        (Some("unwatched"), Some(message), None, Some((directory, cause))) => {
            StoredScanOutcome::NotWatched {
                reason: super::columns::unwatched_reason_of(
                    watched_folder_path,
                    message,
                    directory,
                    &cause,
                )?,
            }
        }
        stored => {
            return Err(DbError::unreadable(
                format!(
                    "folder_scan_roots' status and detail of {}",
                    coven::path_text(watched_folder_path)
                ),
                stored,
            ))
        }
    })
}

impl ImportTables {
    /// The folders bae is scanning, live, for a test.
    #[cfg(test)]
    pub fn subscribe_scanning_folders(&self) -> coven::LiveQuery<Vec<PathBuf>, DbError> {
        self.store.subscribe(TestScanningFoldersParams {}).process(scanning_folders_of)
    }

    /// What each watched folder's scan has stored now.
    pub async fn load_stored_folder_scans(&self) -> Result<Vec<StoredRootScan>, DbError> {
        self.store.read(move |sql| load_stored_folder_scans_on(&sql)).await
    }

    /// Each watched folder's scan status now.
    pub async fn load_folder_scan_statuses(&self) -> Result<Vec<WatchedFolderScanStatus>, DbError> {
        folder_scan_statuses_of(self.store.read_rows(FolderScanStatusesParams {}).await?)
    }

    /// [`Self::load_folder_scan_statuses`], live, for a test that waits on a
    /// scan.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn subscribe_folder_scan_statuses(
        &self,
    ) -> coven::LiveQuery<Vec<WatchedFolderScanStatus>, DbError> {
        self.store.subscribe(FolderScanStatusesParams {}).process(folder_scan_statuses_of)
    }

    /// Hold `root`'s scan as running, as the folder scan coordinator holds a
    /// root that a pass reads, for a test that writes a scan straight to the
    /// tables with no coordinator.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn hold_root_running_for_test(&self, root: &std::path::Path) -> Result<(), DbError> {
        self.hold_root_scans(HeldRootScans::from([(root.to_path_buf(), HeldRootScan::Running)]))
            .await
    }

    /// What the folder scan coordinator holds of each root's scan now.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn load_held_root_scans(&self) -> Result<HeldRootScans, DbError> {
        held_root_scans_of(self.store.read_rows(HeldRootScanRowsParams {}).await?)
    }

    /// What the folder scan coordinator holds of each root's scan, live.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn subscribe_held_root_scans(&self) -> coven::LiveQuery<HeldRootScans, bae_store::DbError> {
        self.store.subscribe(HeldRootScanRowsParams {}).process(held_root_scans_of)
    }

    /// Plant damage for a test: every write to what the folder scan
    /// coordinator holds, in the library under `directory`, fails, as a full
    /// disk fails it.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn fail_held_root_scan_writes_for_test(directory: &std::path::Path) {
        let directory = directory.to_path_buf();
        bae_util::test_spawn::on_blocking_pool(move || {
            for (name, event) in [
                ("fail_held_inserts", "INSERT"),
                ("fail_held_updates", "UPDATE"),
                ("fail_held_deletes", "DELETE"),
            ] {
                bae_store::test_fixtures::planted_damage::plant_in_library_file(
                    &directory,
                    "folder_scan_held",
                    &format!(
                        "CREATE TRIGGER {name} BEFORE {event} ON folder_scan_held \
                         BEGIN SELECT RAISE(ABORT, 'the disk is full'); END;"
                    ),
                );
            }
        })
        .await;
    }

    /// Undo [`Self::fail_held_root_scan_writes_for_test`].
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn take_held_root_scan_writes_for_test(directory: &std::path::Path) {
        let directory = directory.to_path_buf();
        bae_util::test_spawn::on_blocking_pool(move || {
            bae_store::test_fixtures::planted_damage::plant_in_library_file(
                &directory,
                "folder_scan_held",
                "DROP TRIGGER fail_held_inserts; DROP TRIGGER fail_held_updates; \
                 DROP TRIGGER fail_held_deletes;",
            );
        })
        .await;
    }

    /// Store what `held` says of the scan of each root it names, in one write.
    /// A row that already says so stays unwritten, and the other roots' rows
    /// stay as they are.
    pub async fn hold_root_scans(&self, held: HeldRootScans) -> Result<(), DbError> {
        self.store
            .call(move |sql| {
                for (path, root) in &held {
                    hold_root_scan_on(sql, path, root)?;
                }
                Ok(())
            })
            .await
    }

    /// Delete what is held of the scan of each of `roots`, in one write: none of
    /// them is running, and none has a failure that its scan could not store.
    pub async fn release_root_scans(&self, roots: Vec<PathBuf>) -> Result<(), DbError> {
        self.store
            .call(move |sql| {
                for root in &roots {
                    let watched_folder_path = coven::path_bytes(root);
                    sql.run(&ReleaseRootScanParams { watched_folder_path })?;
                }
                Ok(())
            })
            .await
    }

    /// Remove the state the folder scan coordinator kept for every root's
    /// scan. The import service calls this as the library opens, because
    /// those rows describe only the process that wrote them.
    pub async fn clear_held_folder_scans(&self) -> Result<(), DbError> {
        self.store
            .call(|sql| {
                sql.run(&ClearHeldRootScansParams {})?;
                Ok(())
            })
            .await
    }
}

#[cfg(test)]
#[path = "progress_tests.rs"]
pub mod tests;
