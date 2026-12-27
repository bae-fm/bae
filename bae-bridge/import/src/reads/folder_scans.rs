//! The watched folders' scans, as the import list shows them: where each
//! folder's scan stands, and the scan indicator's list of the folders being
//! scanned.

use crate::types::{BridgeFolderScanStatus, BridgeFolderScans, BridgeWatchedFolder};
use bae_store::{exactly_one, DbError, Store};

// Each watched folder's scan status, with the `position` the folders are
// listed in.
coven::fragment!(
    ScanStatusRow {
        watched_folder_path: Vec<u8>,
        status: String,
        detail: Option<String>,
        category: Option<String>,
        unwatched_directory: Option<Vec<u8>>,
        unwatched_cause: Option<String>,
        volume: Option<String>,
        position: sql,
    }
    record BridgeWatchedFolderScanStatus {
        folder: crate::types::BridgeWatchedFolder =
            crate::reads::folder_scans::watched_folder(watched_folder_path)?,
        status: crate::types::BridgeFolderScanStatus = crate::reads::folder_scans::scan_status(
            watched_folder_path,
            status,
            detail,
            category,
            unwatched_directory,
            unwatched_cause,
            volume,
        )?,
    },
    r#"
    SELECT scan.watched_folder_path, scan.status, scan.detail, scan.category,
           scan.unwatched_directory, scan.unwatched_cause, scan.volume, scan.position
    FROM @bae_import_tables::folder_scans::progress::WatchedScanStatus AS scan
"#
);

// Each watched folder's status, in the order the folders are listed.
coven::read!(
    FolderScanStatuses,
    r#"
    SELECT shown.*
    FROM @crate::reads::folder_scans::ScanStatusRow AS shown
    ORDER BY shown.position
"#
);

// Whether any folder's scan failed or left it not watched, and whether any
// folder is being scanned.
coven::read!(
    FolderScanFlags { has_problem: bool, scanning: bool },
    r#"
    SELECT EXISTS (SELECT 1
                   FROM @bae_import_tables::folder_scans::progress::WatchedScanStatus AS scan
                   WHERE scan.status IN ('failed', 'unwatched')) AS has_problem,
           EXISTS (SELECT 1
                   FROM @bae_import_tables::folder_scans::progress::WatchedScanStatus AS scan
                   WHERE scan.status = 'scanning') AS scanning
"#
);

// A folder bae is scanning, with how many folders its scan has stored so far.
coven::fragment!(
    ScanningFolderRow {
        watched_folder_path: Vec<u8>,
        position: sql,
        status: sql,
        found: u64,
    }
    record BridgeScanningFolder {
        folder: crate::types::BridgeWatchedFolder =
            crate::reads::folder_scans::watched_folder(watched_folder_path)?,
        found,
    },
    r#"
    SELECT scan.watched_folder_path, scan.position, scan.status, scan.found
    FROM @bae_import_tables::folder_scans::fragments::ScanStanding AS scan
"#
);

// The folders bae is scanning, in the order the folders are listed.
coven::read!(
    ScanningFolders,
    r#"
    SELECT folder.*
    FROM @crate::reads::folder_scans::ScanningFolderRow AS folder
    WHERE folder.status = 'scanning'
    ORDER BY folder.position
"#
);

/// The watched folder whose stored path is `path`.
pub(crate) fn watched_folder(path: Vec<u8>) -> Result<BridgeWatchedFolder, DbError> {
    let path = bae_store::path_column::decode(path)?;
    Ok(BridgeWatchedFolder::from_core(bae_import::WatchedFolder::from_path(path)))
}

/// Where a watched folder's scan stands, from the columns of its status.
pub(crate) fn scan_status(
    watched_folder_path: Vec<u8>,
    status: String,
    detail: Option<String>,
    category: Option<String>,
    unwatched_directory: Option<Vec<u8>>,
    unwatched_cause: Option<String>,
    volume: Option<String>,
) -> Result<BridgeFolderScanStatus, DbError> {
    let stored = bae_import::tables::folder_scans::stored_scan_status(
        watched_folder_path,
        status,
        detail,
        category,
        unwatched_directory,
        unwatched_cause,
        volume,
    )?;
    Ok(BridgeFolderScanStatus::from_core(stored.status))
}

/// Where each watched folder's scan stands, as its reads return it.
fn folder_scans_of(
    (statuses, flags): (Vec<FolderScanStatusesRow>, Vec<FolderScanFlagsRow>),
) -> Result<BridgeFolderScans, DbError> {
    let statuses =
        statuses.into_iter().map(|row| Ok(row.shown.record()?)).collect::<Result<_, DbError>>()?;
    let FolderScanFlagsRow { has_problem, scanning } =
        exactly_one::<FolderScanFlagsParams, _>(flags)?;
    Ok(BridgeFolderScans { statuses, has_problem, scanning })
}

/// Where each watched folder's scan stands, live.
pub(crate) fn subscribe_folder_scans(
    store: &Store,
) -> coven::LiveQuery<BridgeFolderScans, DbError> {
    store
        .subscribe(coven::Both(FolderScanStatusesParams {}, FolderScanFlagsParams {}))
        .process(folder_scans_of)
}

/// The folders bae is scanning, live.
pub(crate) fn subscribe_scanning_folders(
    store: &Store,
) -> coven::LiveQuery<Vec<crate::types::BridgeScanningFolder>, DbError> {
    store
        .subscribe(ScanningFoldersParams {})
        .process(|rows| rows.into_iter().map(|row| Ok(row.folder.record()?)).collect())
}

#[cfg(test)]
#[path = "folder_scans_tests.rs"]
mod tests;
