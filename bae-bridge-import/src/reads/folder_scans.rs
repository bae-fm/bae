//! The watched folders' scans, as the import list's scan indicator shows them.

use crate::types::BridgeWatchedFolder;
use bae_store::{DbError, Store};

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

/// The folders bae is scanning, live.
pub(crate) fn subscribe_scanning_folders(
    store: &Store,
) -> coven::LiveQuery<Vec<crate::types::BridgeScanningFolder>, DbError> {
    store
        .subscribe(ScanningFoldersParams {})
        .process(|rows| rows.into_iter().map(|row| Ok(row.folder.record()?)).collect())
}
