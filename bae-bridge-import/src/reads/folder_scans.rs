//! The watched folders' scans, as the import list shows them: where each
//! folder's scan stands with the problems the app raises an alert for, and
//! the scan indicator's list of the folders being scanned.

use crate::types::{
    BridgeFolderScanProblem, BridgeFolderScanStatus, BridgeFolderScans, BridgeUnwatchedReason,
    BridgeWatchedFolder,
};
use bae_bridge_shared::BridgeError;
use bae_store::{DbError, Store};

// Each watched folder's scan status, with the `position` the folders are
// listed in.
coven::fragment!(
    ScanStatusRow {
        watched_folder_path: Vec<u8>,
        status: String,
        detail: Option<String>,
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
            unwatched_directory,
            unwatched_cause,
            volume,
        )?,
    },
    r#"
    SELECT scan.watched_folder_path, scan.status, scan.detail, scan.unwatched_directory,
           scan.unwatched_cause, scan.volume, scan.position
    FROM @bae_import::tables::folder_scans::progress::WatchedScanStatus AS scan
"#
);

// A failed or not-watched folder's problem, with what an alert the app raised
// is matched against.
coven::fragment!(
    ScanProblemRow {
        watched_folder_path: Vec<u8>,
        status: String,
        detail: Option<String>,
        unwatched_directory: Option<Vec<u8>>,
        unwatched_cause: Option<String>,
        volume: Option<String>,
        position: sql,
    }
    record BridgeFolderScanAlert {
        folder: crate::types::BridgeWatchedFolder =
            crate::reads::folder_scans::watched_folder(watched_folder_path)?,
        problem: crate::types::BridgeFolderScanProblem = crate::reads::folder_scans::scan_problem(
            watched_folder_path,
            status,
            detail,
            unwatched_directory,
            unwatched_cause,
            volume,
        )?,
    },
    r#"
    SELECT scan.watched_folder_path, scan.status, scan.detail, scan.unwatched_directory,
           scan.unwatched_cause, scan.volume, scan.position
    FROM @bae_import::tables::folder_scans::progress::WatchedScanStatus AS scan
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
// folder is being scanned, beside each problem owed an alert, in the order the
// folders are listed: a failed or not-watched folder that is not among the
// raised alerts `raised` names, a JSON array of each one's folder path in hex,
// status and detail. One row with no alert when none is owed.
coven::read!(
    FolderScanAlerts(raised: String) { has_problem: bool, scanning: bool },
    r#"
    SELECT EXISTS (SELECT 1
                   FROM @bae_import::tables::folder_scans::progress::WatchedScanStatus AS scan
                   WHERE scan.status IN ('failed', 'unwatched')) AS has_problem,
           EXISTS (SELECT 1
                   FROM @bae_import::tables::folder_scans::progress::WatchedScanStatus AS scan
                   WHERE scan.status = 'scanning') AS scanning,
           owed.*
    FROM (SELECT 1) AS flags
    LEFT JOIN @crate::reads::folder_scans::ScanProblemRow AS owed
           ON owed.status IN ('failed', 'unwatched')
          AND NOT EXISTS (SELECT 1 FROM json_each(:raised) AS alert
                          WHERE unhex(alert.value ->> 0) = owed.watched_folder_path
                            AND alert.value ->> 1 = owed.status
                            AND alert.value ->> 2 = owed.detail)
    ORDER BY owed.position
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
    FROM @bae_import::tables::folder_scans::fragments::ScanStanding AS scan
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
    unwatched_directory: Option<Vec<u8>>,
    unwatched_cause: Option<String>,
    volume: Option<String>,
) -> Result<BridgeFolderScanStatus, DbError> {
    let stored = bae_import::WatchedFolderScanStatus::stored(
        watched_folder_path,
        status,
        detail,
        unwatched_directory,
        unwatched_cause,
        volume,
    )?;
    Ok(BridgeFolderScanStatus::from_core(stored.status))
}

/// What is wrong with a watched folder that owes an alert, from the columns of
/// its status.
pub(crate) fn scan_problem(
    watched_folder_path: Vec<u8>,
    status: String,
    detail: Option<String>,
    unwatched_directory: Option<Vec<u8>>,
    unwatched_cause: Option<String>,
    volume: Option<String>,
) -> Result<BridgeFolderScanProblem, DbError> {
    let status = scan_status(
        watched_folder_path,
        status,
        detail,
        unwatched_directory,
        unwatched_cause,
        volume,
    )?;
    Ok(match status {
        BridgeFolderScanStatus::Failed { error, .. } => BridgeFolderScanProblem::Failed { error },
        BridgeFolderScanStatus::NotWatched { reason, .. } => {
            BridgeFolderScanProblem::NotWatched { reason }
        }
        other => {
            return Err(DbError::unreadable(
                "folder_scan_status of an owed alert",
                format!("{other:?}"),
            ))
        }
    })
}

/// An alert the app raised, as the alerts read matches it: the folder's
/// stored path, the status its problem leaves the folder in, and that
/// status's detail.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct RaisedScanAlert {
    watched_folder_path: Vec<u8>,
    status: &'static str,
    detail: String,
}

/// The alerts the app raised while it runs, which the folder scans' read takes
/// in its request.
pub type RaisedScanAlerts = std::collections::BTreeSet<RaisedScanAlert>;

impl RaisedScanAlert {
    /// The alert the app says it raised; a path that is no path is the app's
    /// mistake.
    pub(crate) fn of(alert: BridgeFolderScanAlert) -> Result<Self, BridgeError> {
        let BridgeFolderScanAlert { folder, problem } = alert;
        let path = bae_bridge_shared::from_app::path(folder.path)?;
        let (status, detail) = match problem {
            BridgeFolderScanProblem::Failed { error } => ("failed", error),
            BridgeFolderScanProblem::NotWatched {
                reason: BridgeUnwatchedReason { message, .. },
            } => ("unwatched", message),
        };
        Ok(Self { watched_folder_path: coven::path_bytes(&path), status, detail })
    }
}

/// `raised` as the JSON array [`FolderScanAlerts`] binds.
fn raised_alerts_json(raised: &RaisedScanAlerts) -> String {
    serde_json::to_string(
        &raised
            .iter()
            .map(|alert| {
                (hex::encode(&alert.watched_folder_path), alert.status, alert.detail.as_str())
            })
            .collect::<Vec<_>>(),
    )
    .expect("raised alerts serialize as JSON")
}

/// The reads of where each watched folder's scan stands, with an alert for
/// each problem not among `raised`.
fn folder_scans_read(
    raised: &RaisedScanAlerts,
) -> coven::Both<FolderScanStatusesParams, FolderScanAlertsParams> {
    coven::Both(
        FolderScanStatusesParams {},
        FolderScanAlertsParams { raised: raised_alerts_json(raised) },
    )
}

/// Where each watched folder's scan stands, as its reads return it.
fn folder_scans_of(
    (statuses, alerts): (Vec<FolderScanStatusesRow>, Vec<FolderScanAlertsRow>),
) -> Result<BridgeFolderScans, DbError> {
    let statuses =
        statuses.into_iter().map(|row| Ok(row.shown.record()?)).collect::<Result<_, DbError>>()?;
    // Every row holds the same flags.
    let (has_problem, scanning) = alerts
        .first()
        .map(|row| (row.has_problem, row.scanning))
        .ok_or_else(|| DbError::unreadable("the folder scans' flags", None::<String>))?;
    let alerts = alerts
        .into_iter()
        .filter_map(|row| row.owed)
        .map(|owed| Ok(owed.record()?))
        .collect::<Result<_, DbError>>()?;
    Ok(BridgeFolderScans { statuses, has_problem, scanning, alerts })
}

/// Where each watched folder's scan stands, live, with an alert for each
/// problem not among the raised alerts the request names, which start as none.
/// A new request changes them on the same query.
pub(crate) fn subscribe_folder_scans(
    store: &Store,
) -> coven::ReconfigurableLiveQuery<RaisedScanAlerts, BridgeFolderScans, DbError> {
    store
        .subscribe_reconfigurable(RaisedScanAlerts::new(), |raised| Ok(folder_scans_read(raised)))
        .process(|_, rows| folder_scans_of(rows))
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
