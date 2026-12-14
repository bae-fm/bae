//! The watched folders' scans as the import list reads them: the flags of its
//! chrome, and the problems it lists an alert for.

use super::{subscribe_folder_scans, RaisedScanAlert, RaisedScanAlerts};
use crate::types::{BridgeFolderScanAlert, BridgeFolderScanProblem, BridgeFolderScans};
use bae_import::tables::ImportTables;
use bae_util::test_channels::HANG_GUARD;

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
    tables.finish_folder_scan(root, generation, error).await.unwrap();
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

/// The folder scans read with `raised` as the alerts the app raised.
async fn read(store: &bae_store::Store, raised: &[BridgeFolderScanAlert]) -> BridgeFolderScans {
    let raised: RaisedScanAlerts =
        raised.iter().cloned().map(|alert| RaisedScanAlert::of(alert).unwrap()).collect();
    let mut live = subscribe_folder_scans(store);
    live.requests().set(raised.clone()).unwrap();
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            let event = live.next_inline().await.expect("the query stays open");
            if event.request == raised {
                break event.result.unwrap();
            }
        }
    })
    .await
    .expect("the request delivers")
}

/// The error of each failed scan's alert in `scans`, and the message of each
/// unwatched folder's.
fn problems(scans: &BridgeFolderScans) -> Vec<(&'static str, &str)> {
    scans
        .alerts
        .iter()
        .map(|alert| match &alert.problem {
            BridgeFolderScanProblem::Failed { error } => ("failed", error.as_str()),
            BridgeFolderScanProblem::NotWatched { reason } => ("unwatched", &*reason.message),
        })
        .collect()
}

/// The read lists an alert for each folder's problem that is not among the
/// alerts the app raised: a raised problem stays unlisted, and the read lists
/// a problem with another detail, or with the same detail of another kind. The
/// folder's problem stands while its alert is raised.
#[tokio::test]
async fn the_folder_scans_list_each_problem_the_app_raised_no_alert_for() {
    let (store, tables, root, _temp) = watching_music().await;
    scan_ends(&tables, &root, Some("offline")).await;

    let first = read(&store, &[]).await;
    assert_eq!(problems(&first), [("failed", "offline")]);
    assert!(first.has_problem);
    let raised = first.alerts;

    let after = read(&store, &raised).await;
    assert_eq!(after.alerts, []);
    assert!(after.has_problem);

    scan_ends(&tables, &root, Some("no such column")).await;
    assert_eq!(problems(&read(&store, &raised).await), [("failed", "no such column")]);

    scan_ends_unwatched(&tables, &root, "offline").await;
    assert_eq!(problems(&read(&store, &raised).await), [("unwatched", "offline")]);
}

/// The flags of the list's chrome follow each folder's status: a scan held as
/// running is scanning with no problem, and a finished one is neither.
#[tokio::test]
async fn the_folder_scans_flag_a_running_scan() {
    let (store, tables, root, _temp) = watching_music().await;
    tables.hold_root_running_for_test(&root).await.unwrap();
    let generation = tables.begin_folder_scan(&root, bae_import::VolumeKind::Local).await.unwrap();

    let running = read(&store, &[]).await;
    assert!(running.scanning);
    assert!(!running.has_problem);

    tables.finish_folder_scan(&root, generation, None).await.unwrap();
    let done = read(&store, &[]).await;
    assert!(!done.scanning);
    assert!(!done.has_problem);
}
