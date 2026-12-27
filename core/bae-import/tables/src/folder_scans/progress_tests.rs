//! What each watched folder's scan stored, as its live query reads it.

use crate::tests::*;
use bae_records::test_fixtures::live_query::live_db;
use bae_store::test_fixtures::query_plan::plan_of;
use bae_util::test_channels::HANG_GUARD;

/// The tables of a library watching `/music`, with its root.
async fn watching_music(
) -> (crate::ImportTables, std::path::PathBuf, bae_util::test_files::TestFolder) {
    let (db, temp) = live_db(crate::TEST_SCHEMA).await;
    let tables = crate::ImportTables::new(db);
    let root = bae_import_base::watched_path::host_root("/music");
    tables.add_watched_import_folder(&root).await.unwrap();
    (tables, root, temp)
}

/// `/music`'s scan held as running.
fn running(root: &std::path::Path) -> bae_import_base::folder_scan_status::HeldRootScans {
    bae_import_base::folder_scan_status::HeldRootScans::from([(
        root.to_path_buf(),
        bae_import_base::folder_scan_status::HeldRootScan::Running,
    )])
}

/// An import's failure, saying `detail`.
fn import_error(detail: &str) -> bae_diagnostics::UiError {
    bae_diagnostics::UiError::diagnostic(bae_diagnostics::UiErrorCategory::Import, detail)
}

/// `/music`'s scan held as failed with `error`, its scan unable to store it,
/// on `volume`.
fn unstored(
    root: &std::path::Path,
    error: &str,
    volume: bae_import_base::VolumeKind,
) -> bae_import_base::folder_scan_status::HeldRootScans {
    bae_import_base::folder_scan_status::HeldRootScans::from([(
        root.to_path_buf(),
        bae_import_base::folder_scan_status::HeldRootScan::UnstoredFailure(
            bae_import_base::folder_scan_status::UnstoredScanFailure {
                error: import_error(error),
                volume,
            },
        ),
    )])
}

/// The found count of each folder that the scanning folders list.
fn found_counts(folders: &[(std::path::PathBuf, u64)]) -> Vec<u64> {
    folders.iter().map(|(_, found)| *found).collect()
}

/// The only watched folder's status.
async fn only_status(tables: &crate::ImportTables) -> bae_import_base::FolderScanStatus {
    let statuses = tables.load_folder_scan_statuses().await.unwrap();
    let [status] = <[_; 1]>::try_from(statuses).expect("the library watches one root");
    status.status
}

/// What the stopped pass's folder shows when its generation stored no
/// outcome and nothing reads it.
const STOPPED: &str = "the scan stopped before bae stored its result";

/// An open generation is scanning while the coordinator holds its folder as
/// running, until the walk stores its outcome. The walk's stored folders do
/// not wake the statuses, whose next value is the outcome: the scanning
/// folders' count has a read of its own.
#[tokio::test]
async fn statuses_follow_the_walk_in_flight() {
    let (tables, root, _temp) = watching_music().await;
    let root = &root;
    tables.hold_root_scans(running(root)).await.unwrap();
    let generation =
        tables.begin_folder_scan(root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables.save_folder_scan_item(root, generation, &scan_candidate(root, "first")).await.unwrap();

    let mut live = tables.subscribe_folder_scan_statuses();
    let initial = live.next_inline().await.expect("the query stays open").unwrap();
    assert_eq!(
        initial[0].status,
        bae_import_base::FolderScanStatus::Scanning { on_network_volume: false }
    );

    tables.save_folder_scan_item(root, generation, &scan_candidate(root, "second")).await.unwrap();

    tables.finish_folder_scan(root, generation, None).await.unwrap();
    let complete = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("finishing the scan wakes the statuses")
        .expect("the query stays open")
        .unwrap();
    assert_eq!(
        complete[0].status,
        bae_import_base::FolderScanStatus::Complete { on_network_volume: false }
    );
}

/// The scanning folders list each folder that the coordinator holds as
/// running and whose generation has stored no outcome, with the folders its
/// walk has stored, live. Each folder the walk stores adds one to the count,
/// and the walk's end takes the folder off the list.
#[tokio::test]
async fn scanning_folders_follow_the_walk_in_flight() {
    let (tables, root, _temp) = watching_music().await;
    let root = &root;
    tables.hold_root_scans(running(root)).await.unwrap();
    let generation =
        tables.begin_folder_scan(root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables.save_folder_scan_item(root, generation, &scan_candidate(root, "first")).await.unwrap();

    let mut live = tables.subscribe_scanning_folders();
    let initial = live.next_inline().await.expect("the query stays open").unwrap();
    assert_eq!(initial, [(root.clone(), 1)]);

    tables.save_folder_scan_item(root, generation, &scan_candidate(root, "second")).await.unwrap();
    let grown = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("a stored folder wakes the scanning folders")
        .expect("the query stays open")
        .unwrap();
    assert_eq!(found_counts(&grown), [2]);

    tables.finish_folder_scan(root, generation, None).await.unwrap();
    let done = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("finishing the scan wakes the scanning folders")
        .expect("the query stays open")
        .unwrap();
    assert!(done.is_empty(), "the scanning folders do not list a finished scan");
}

/// A generation with no outcome that the coordinator does not hold as
/// running ended without storing one: its folder's status is Failed with the
/// stopped error, never Scanning.
#[tokio::test]
async fn an_unfinished_scan_nothing_reads_failed() {
    let (tables, root, _temp) = watching_music().await;
    tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();

    assert_eq!(
        only_status(&tables).await,
        bae_import_base::FolderScanStatus::Failed {
            error: import_error(STOPPED),
            on_network_volume: false
        }
    );
}

/// A failure the scan could not store is the folder's status, over whatever
/// an earlier pass stored, and the folder's next pass clears it.
#[tokio::test]
async fn a_failure_the_store_refused_is_the_status() {
    let (tables, root, _temp) = watching_music().await;
    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables.finish_folder_scan(&root, generation, None).await.unwrap();

    tables
        .hold_root_scans(unstored(&root, "the disk is full", bae_import_base::VolumeKind::Local))
        .await
        .unwrap();
    assert_eq!(
        only_status(&tables).await,
        bae_import_base::FolderScanStatus::Failed {
            error: import_error("the disk is full"),
            on_network_volume: false
        }
    );

    tables
        .hold_root_scans(bae_import_base::folder_scan_status::HeldRootScans::new())
        .await
        .unwrap();
    assert_eq!(
        only_status(&tables).await,
        bae_import_base::FolderScanStatus::Complete { on_network_volume: false }
    );
}

/// A whole-root pass that has not opened its generation yet leaves the last
/// outcome standing, and one that stored its outcome shows it before the
/// coordinator stops holding the folder as running.
#[tokio::test]
async fn a_stored_outcome_stands_while_the_root_is_being_read() {
    let (tables, root, _temp) = watching_music().await;
    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    let failure = import_error("share disconnected");
    tables.finish_folder_scan(&root, generation, Some(&failure)).await.unwrap();
    tables.hold_root_scans(running(&root)).await.unwrap();

    assert_eq!(
        only_status(&tables).await,
        bae_import_base::FolderScanStatus::Failed { error: failure, on_network_volume: false }
    );
}

/// A folder that no scan has opened a generation for shows Not scanned
/// until the coordinator holds a failure for it, on the volume the failing
/// pass found it on.
#[tokio::test]
async fn a_folder_with_no_scan_is_listed_once_its_failure_is_held() {
    let (tables, root, _temp) = watching_music().await;
    for held in [bae_import_base::folder_scan_status::HeldRootScans::new(), running(&root)] {
        tables.hold_root_scans(held).await.unwrap();
        assert_eq!(only_status(&tables).await, bae_import_base::FolderScanStatus::NotScanned);
    }

    tables
        .hold_root_scans(unstored(&root, "the disk is full", bae_import_base::VolumeKind::Network))
        .await
        .unwrap();
    assert_eq!(
        tables.load_folder_scan_statuses().await.unwrap(),
        [bae_import_base::WatchedFolderScanStatus {
            folder: bae_import_base::WatchedFolder {
                path: root.clone(),
                name: "music".to_string()
            },
            status: bae_import_base::FolderScanStatus::Failed {
                error: import_error("the disk is full"),
                on_network_volume: true
            },
        }]
    );
}

/// A tree that the scan read in full but bae could not watch every directory
/// of has its own status, with the reason: it is neither complete nor a
/// failed scan, and it is not scanning.
#[tokio::test]
async fn a_tree_read_but_not_watched_is_its_own_status() {
    let (tables, root, _temp) = watching_music().await;
    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables
        .finish_folder_scan_unwatched(
            &root,
            generation,
            &watch_refusal(&root, "too many open files"),
        )
        .await
        .unwrap();

    let status = only_status(&tables).await;
    assert_eq!(
        status,
        bae_import_base::FolderScanStatus::NotWatched {
            reason: unwatched(&root, "too many open files"),
            on_network_volume: false
        }
    );
    let bae_import_base::FolderScanStatus::NotWatched { reason, .. } = status else {
        panic!("the scan reports the failed watch");
    };
    assert_eq!(reason.into_parts().0, "music/a");
}

#[tokio::test]
async fn a_scan_refuses_to_record_a_watch_failure_outside_its_root() {
    let (db, _temp, heard) =
        bae_store::test_fixtures::temp_db_hearing_bugs(crate::TEST_SCHEMA).await;
    let tables = crate::ImportTables::new(db);
    let root = bae_import_base::watched_path::host_root("/music");
    tables.add_watched_import_folder(&root).await.unwrap();
    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    let mut reason = watch_refusal(&root, "directory watch refused");
    reason.directory = root.with_file_name("other");

    let error = tables.finish_folder_scan_unwatched(&root, generation, &reason).await.unwrap_err();

    assert!(error.to_string().contains("other"), "{error}");
    let reports = heard.take();
    assert_eq!(reports.len(), 1, "{reports:?}");
    let scans = tables.load_stored_folder_scans().await.unwrap();
    assert_eq!(
        scans[0].last_scan.as_ref().unwrap().outcome,
        bae_import_base::StoredScanOutcome::Unfinished
    );
}

/// Why `a` under the root could not be watched.
fn watch_refusal(root: &std::path::Path, message: &str) -> bae_import_base::WatchRefusal {
    bae_import_base::WatchRefusal {
        directory: root.join("a"),
        cause: bae_import_base::UnwatchedCause::LimitReached,
        message: message.to_string(),
    }
}

fn unwatched(root: &std::path::Path, message: &str) -> bae_import_base::UnwatchedReason {
    bae_import_base::UnwatchedReason::of(root, watch_refusal(root, message)).unwrap()
}

/// The library opens with nothing the coordinator held.
#[tokio::test]
async fn opening_the_library_clears_what_the_coordinator_held() {
    let (tables, root, _temp) = watching_music().await;
    let other = bae_import_base::watched_path::host_root("/other");
    tables.hold_root_scans(running(&root)).await.unwrap();
    tables.hold_root_scans(running(&other)).await.unwrap();

    tables.clear_held_folder_scans().await.unwrap();

    assert_eq!(tables.load_held_root_scans().await.unwrap(), Default::default());
}

/// Whether a watched folder is on a network volume is what its scan recorded
/// when it began — not something reading the statuses asks the filesystem,
/// which for a share that stopped answering would wait as long as the mount.
/// A folder on this machine's disk recorded as network reads as network.
#[tokio::test]
async fn stored_scans_read_the_volume_their_scan_recorded() {
    let (db, _temp) = live_db(crate::TEST_SCHEMA).await;
    let tables = crate::ImportTables::new(db.clone());
    let root = &bae_import_base::watched_path::host_root("/music");
    tables.add_watched_import_folder(root).await.unwrap();
    let generation =
        tables.begin_folder_scan(root, bae_import_base::VolumeKind::Network).await.unwrap();
    tables.finish_folder_scan(root, generation, None).await.unwrap();

    let scans = tables.load_stored_folder_scans().await.unwrap();

    assert!(scans[0].last_scan.as_ref().expect("the scan began").on_network_volume);
}

/// A rescan retains the previous generation until the new walk succeeds, but
/// the found count is only the entries encountered by the generation in
/// flight.
#[tokio::test]
async fn found_counts_count_only_the_generation_in_flight() {
    let (db, _temp) = live_db(crate::TEST_SCHEMA).await;
    let tables = crate::ImportTables::new(db.clone());
    let root = &bae_import_base::watched_path::host_root("/music");
    tables.add_watched_import_folder(root).await.unwrap();
    let old_generation =
        tables.begin_folder_scan(root, bae_import_base::VolumeKind::Local).await.unwrap();
    for name in ["retained", "encountered"] {
        tables
            .save_folder_scan_item(root, old_generation, &scan_candidate(root, name))
            .await
            .unwrap();
    }
    tables.finish_folder_scan(root, old_generation, None).await.unwrap();

    let current_generation =
        tables.begin_folder_scan(root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables
        .save_folder_scan_item(root, current_generation, &scan_candidate(root, "encountered"))
        .await
        .unwrap();

    tables.hold_root_scans(running(root)).await.unwrap();

    assert_eq!(found_counts(&tables.load_scanning_folders().await.unwrap()), [1]);
}

/// The stored scans list the watched folders in the order they are listed,
/// read in that order from their positions' index: the folder added first
/// comes first, whatever its path.
#[tokio::test]
async fn stored_scans_list_the_folders_in_their_order() {
    let (db, _temp) = live_db(crate::TEST_SCHEMA).await;
    let tables = crate::ImportTables::new(db.clone());
    let roots = [
        bae_import_base::watched_path::host_root("/zeta"),
        bae_import_base::watched_path::host_root("/alpha"),
    ];
    for root in &roots {
        tables.add_watched_import_folder(root).await.unwrap();
    }
    for root in roots.iter().rev() {
        tables.begin_folder_scan(root, bae_import_base::VolumeKind::Local).await.unwrap();
    }

    let scans = tables.load_stored_folder_scans().await.unwrap();
    assert_eq!(
        scans.iter().map(|scan| scan.watched_folder_path.clone()).collect::<Vec<_>>(),
        roots
    );

    let plan = db.read(|sql| Ok(plan_of(&sql, &super::StoredFolderScansParams {})?)).await.unwrap();
    assert!(
        !plan.iter().any(|step| step.contains("TEMP B-TREE")),
        "the read sorts after reading: {plan:?}"
    );
}

/// The statuses and the scanning folders list the folders in the order the
/// person added them, which each query reads from their positions' index.
#[tokio::test]
async fn statuses_list_the_folders_in_their_order_from_the_index() {
    let (db, _temp) = live_db(crate::TEST_SCHEMA).await;
    let tables = crate::ImportTables::new(db.clone());
    let roots = [
        bae_import_base::watched_path::host_root("/zeta"),
        bae_import_base::watched_path::host_root("/alpha"),
    ];
    for root in &roots {
        tables.add_watched_import_folder(root).await.unwrap();
    }
    let statuses = tables.load_folder_scan_statuses().await.unwrap();
    assert_eq!(statuses.iter().map(|status| status.folder.path.clone()).collect::<Vec<_>>(), roots);

    let plans = db
        .read(|sql| {
            Ok([
                plan_of(&sql, &super::FolderScanStatusesParams {})?,
                plan_of(&sql, &crate::folder_scans::test_reads::TestScanningFoldersParams {})?,
            ])
        })
        .await
        .unwrap();
    for plan in plans {
        assert!(
            !plan.iter().any(|step| step.contains("TEMP B-TREE")),
            "the read sorts after reading: {plan:?}"
        );
    }
}

/// A watched folder no scan has opened a generation for is listed with no
/// scan, in its place among the others.
#[tokio::test]
async fn stored_scans_list_a_folder_no_scan_has_begun() {
    let (db, _temp) = live_db(crate::TEST_SCHEMA).await;
    let tables = crate::ImportTables::new(db.clone());
    let scanned = bae_import_base::watched_path::host_root("/scanned");
    let never = bae_import_base::watched_path::host_root("/never");
    tables.add_watched_import_folder(&never).await.unwrap();
    tables.add_watched_import_folder(&scanned).await.unwrap();
    let generation =
        tables.begin_folder_scan(&scanned, bae_import_base::VolumeKind::Local).await.unwrap();
    tables.finish_folder_scan(&scanned, generation, None).await.unwrap();

    assert_eq!(
        tables.load_stored_folder_scans().await.unwrap(),
        [
            bae_import_base::StoredRootScan { watched_folder_path: never, last_scan: None },
            bae_import_base::StoredRootScan {
                watched_folder_path: scanned,
                last_scan: Some(bae_import_base::StoredScan {
                    outcome: bae_import_base::StoredScanOutcome::Complete,
                    on_network_volume: false,
                }),
            },
        ]
    );
}

/// The scanning folders' read of a running scan with 100 candidates takes
/// at most four steps for each candidate: ten times the candidates cost no
/// more than ten times the steps.
#[tokio::test]
async fn reading_the_scanning_folders_counts_off_an_index() {
    let (db, _temp) = live_db(crate::TEST_SCHEMA).await;
    let tables = crate::ImportTables::new(db.clone());
    let root = &bae_import_base::watched_path::host_root("/music");
    tables.add_watched_import_folder(root).await.unwrap();
    let generation =
        tables.begin_folder_scan(root, bae_import_base::VolumeKind::Local).await.unwrap();
    let counter = db.track_work_for_test().await.unwrap();
    tables.hold_root_scans(running(root)).await.unwrap();
    let mut stored = 0;
    let mut found_steps = Vec::new();
    for size in [10, 100] {
        let items = (stored..size)
            .map(|index| {
                crate::folder_scans::FolderEntryToWrite::Release(
                    crate::folder_scans::ScanItemToWrite {
                        item: scan_candidate(root, &format!("a{index}")),
                        seed: crate::folder_scans::ScanItemSeed::Tags(None),
                        folder_date: None,
                    },
                )
            })
            .collect();
        tables.save_folder_scan_items(root, generation, items).await.unwrap().unwrap();
        stored = size;
        counter.take();
        let folders = tables.load_scanning_folders().await.unwrap();
        assert_eq!(found_counts(&folders), [size]);
        found_steps.push(counter.take().app_read_steps);
    }
    assert!(
        found_steps[1] <= 4 * 100,
        "counting 100 candidates took {} steps, over four each",
        found_steps[1]
    );
}

/// The scanning folders' read counts the folders of a scan's root and current
/// generation from the index of folder candidates, and bae stores no separate
/// count.
#[tokio::test]
async fn the_found_count_is_counted_off_the_found_folders_index() {
    let (db, _temp) = live_db(crate::TEST_SCHEMA).await;
    let plan = db
        .read(|sql| {
            Ok(plan_of(&sql, &crate::folder_scans::test_reads::TestScanningFoldersParams {})?)
        })
        .await
        .unwrap();
    assert!(
        plan.iter().any(|step| step.contains("USING COVERING INDEX idx_scan_candidate_found")),
        "the count walks the index of a root's folders: {plan:?}"
    );
}
