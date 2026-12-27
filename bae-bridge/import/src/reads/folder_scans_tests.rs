//! The watched folders' scans as the import list reads them: each folder's
//! status, and the flags of the list's chrome.

use super::subscribe_folder_scans;
use crate::types::{BridgeFolderScanStatus, BridgeFolderScans};
use bae_bridge_shared::BridgeError;
use bae_diagnostics::{UiError, UiErrorCategory};
use bae_import::tables::ImportTables;

/// The import tables of a library watching one folder, with that folder.
async fn watching_music() -> (bae_store::Store, ImportTables, std::path::PathBuf, impl Sized) {
    let (store, temp, _bugs) =
        bae_store::test_fixtures::temp_db_hearing_bugs(bae_app_base::SCHEMA).await;
    let tables = ImportTables::new(store.clone());
    let root = temp.path().join("music");
    tables.add_watched_import_folder(&root).await.unwrap();
    (store, tables, root, temp)
}

/// Store a scan of `root` that ends with `error`, or complete with none.
async fn scan_ends(tables: &ImportTables, root: &std::path::Path, error: Option<&str>) {
    let generation = tables.begin_folder_scan(root, bae_import::VolumeKind::Local).await.unwrap();
    let error = error.map(|detail| UiError::diagnostic(UiErrorCategory::FolderScan, detail));
    tables.finish_folder_scan(root, generation, error.as_ref()).await.unwrap();
}

/// Store a scan of `root` that read it in full, with `message` as why a
/// directory in it could not be watched.
async fn scan_ends_unwatched(tables: &ImportTables, root: &std::path::Path, message: &str) {
    let generation = tables.begin_folder_scan(root, bae_import::VolumeKind::Local).await.unwrap();
    let refusal = bae_import::WatchRefusal {
        directory: root.join("a"),
        cause: bae_import::UnwatchedCause::LimitReached,
        message: message.to_string(),
    };
    tables.finish_folder_scan_unwatched(root, generation, &refusal).await.unwrap();
}

/// The folder scans as they stand now.
async fn read(store: &bae_store::Store) -> BridgeFolderScans {
    subscribe_folder_scans(store).next_inline().await.expect("the query stays open").unwrap()
}

/// A folder whose scan failed and one that is not watched each flag a
/// problem, with the error or the system's message on the folder's status.
#[tokio::test]
async fn the_folder_scans_flag_a_failed_and_an_unwatched_folder() {
    let (store, tables, root, _temp) = watching_music().await;
    scan_ends(&tables, &root, Some("offline")).await;

    let failed = read(&store).await;
    assert!(failed.has_problem);
    assert!(matches!(
        &failed.statuses[..],
        [folder] if matches!(
            &folder.status,
            BridgeFolderScanStatus::Failed {
                error: BridgeError::Diagnostic { detail, .. },
                ..
            } if detail == "offline"
        )
    ));

    scan_ends_unwatched(&tables, &root, "limit reached").await;

    let unwatched = read(&store).await;
    assert!(unwatched.has_problem);
    assert!(matches!(
        &unwatched.statuses[..],
        [folder] if matches!(
            &folder.status,
            BridgeFolderScanStatus::NotWatched { reason, .. } if reason.message == "limit reached"
        )
    ));
}

/// The flags of the list's chrome follow each folder's status: a scan held as
/// running is scanning with no problem, and a finished one is neither.
#[tokio::test]
async fn the_folder_scans_flag_a_running_scan() {
    let (store, tables, root, _temp) = watching_music().await;
    tables.hold_root_running_for_test(&root).await.unwrap();
    let generation = tables.begin_folder_scan(&root, bae_import::VolumeKind::Local).await.unwrap();

    let running = read(&store).await;
    assert!(running.scanning);
    assert!(!running.has_problem);

    tables.finish_folder_scan(&root, generation, None).await.unwrap();
    let done = read(&store).await;
    assert!(!done.scanning);
    assert!(!done.has_problem);
}
