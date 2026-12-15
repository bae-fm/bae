//! The list's order by the dates its folders were found: the dates a scan
//! stores for a folder, kept across rescans and rewrites, and a joined
//! release's earliest of them.

use super::*;
use crate::folder_scanner::{FolderDate, ScanItem};
use crate::tables::import_list::tests::*;
use crate::tables::tests::*;
use crate::FolderCandidate;
use crate::{ImportListOrder, TriageTab};
use bae_store::test_fixtures::fixed_now;
use coven::FixedClock;
use std::sync::Arc;

#[tokio::test]
async fn the_list_orders_by_the_dates_stored_for_its_folders() {
    let (db, _tmp, root) = watched_root().await;
    let tables = crate::tables::ImportTables::new(db.clone());
    tables.add_watched_import_folder(&root).await.unwrap();
    let generation = tables.begin_folder_scan(&root, crate::VolumeKind::Local).await.unwrap();
    for (name, date) in [
        ("A", Some(FolderDate::Created(100))),
        ("B", Some(FolderDate::AddedToDirectory(200))),
        ("C", None),
    ] {
        tables
            .save_folder_scan_items(
                &root,
                generation,
                vec![crate::tables::FolderEntryToWrite::Release(crate::tables::ScanItemToWrite {
                    item: ScanItem::Valid(candidate(&root, name)),
                    seed: crate::tables::ScanItemSeed::Tags(None),
                    folder_date: date,
                })],
            )
            .await
            .unwrap();
    }
    let list = ImportList::new(db.clone());
    let names = |projection: crate::list::ImportListRead| {
        rows(&projection).into_iter().map(|row| row.folder_name).collect::<Vec<_>>()
    };
    assert_eq!(
        names(list.load_import_list_read(request(TriageTab::Pending).await).await.unwrap()),
        ["C", "B", "A"]
    );
    let later_db = db.under_clock_for_test(Arc::new(FixedClock::new(
        (fixed_now() + time::Duration::days(1)).into(),
    )));
    let later = crate::tables::ImportTables::new(later_db.clone());
    let generation = later.begin_folder_scan(&root, crate::VolumeKind::Local).await.unwrap();
    for name in ["A", "B", "C"] {
        let original = candidate(&root, name);
        // A tentative write and a rewrite with new files both keep the
        // dates, even with no filesystem date this time.
        later
            .save_folder_scan_item(&root, generation, &ScanItem::Discovered(original.clone()))
            .await
            .unwrap();
        let mut changed = original;
        changed.files.files[0].file.version.size += 1;
        later.save_folder_scan_item(&root, generation, &ScanItem::Valid(changed)).await.unwrap();
    }
    later.finish_folder_scan(&root, generation, None).await.unwrap();
    let later_list = ImportList::new(later_db);
    assert_eq!(
        names(later_list.load_import_list_read(request(TriageTab::Pending).await).await.unwrap()),
        ["C", "B", "A"]
    );
    let mut ascending = request(TriageTab::Pending).await;
    ascending.view.order = ImportListOrder::OldestFirst;
    assert_eq!(names(later_list.load_import_list_read(ascending).await.unwrap()), ["A", "B", "C"]);
}

/// `db` under a clock `days` after the fixtures' pinned instant.
fn days_later(db: &Store, days: i64) -> Store {
    db.under_clock_for_test(Arc::new(FixedClock::new(
        (fixed_now() + time::Duration::days(days)).into(),
    )))
}

/// One completed scan of `root` finding `folders`.
async fn scan(db: &Store, root: &std::path::Path, folders: &[&FolderCandidate]) {
    let tables = crate::tables::ImportTables::new(db.clone());
    let generation = tables.begin_folder_scan(root, crate::VolumeKind::Local).await.unwrap();
    for folder in folders {
        tables
            .save_folder_scan_item(root, generation, &ScanItem::Valid((*folder).clone()))
            .await
            .unwrap();
    }
    tables.finish_folder_scan(root, generation, None).await.unwrap();
}

/// Folders joined into one release are dated by the earliest of them: the
/// joined row sorts where that folder did, not as a release found at the join.
#[tokio::test]
async fn joined_folders_sort_by_the_earliest_found_of_them() {
    let (db, _tmp, root) = watched_root().await;
    crate::tables::ImportTables::new(db.clone()).add_watched_import_folder(&root).await.unwrap();
    let older = candidate(&root, "Older");
    let middle = candidate(&root, "Middle");
    let newest = candidate(&root, "Newest");
    scan(&db, &root, &[&older]).await;
    scan(&days_later(&db, 1), &root, &[&older, &middle]).await;
    scan(&days_later(&db, 2), &root, &[&older, &middle, &newest]).await;

    let listed = |db: Store, order: ImportListOrder| async move {
        let mut request = request(TriageTab::Pending).await;
        request.view.order = order;
        let import_list = crate::tables::import_list::ImportList::new(db);
        rows(&import_list.load_import_list_read(request).await.unwrap())
            .into_iter()
            .map(|row| (row.candidate_key, row.folder_name))
            .collect::<Vec<_>>()
    };
    let key = |folder: &FolderCandidate| folder.key();
    assert_eq!(
        listed(db.clone(), ImportListOrder::NewestFirst).await,
        [
            (key(&newest), "Newest".to_string()),
            (key(&middle), "Middle".to_string()),
            (key(&older), "Older".to_string()),
        ]
    );

    let joined = days_later(&db, 3);
    crate::tables::ImportTables::new(joined.clone())
        .combine_releases(
            crate::CandidateKey::grouping("joined"),
            vec![older.clone(), newest.clone()],
        )
        .await
        .unwrap();
    assert_eq!(
        listed(joined.clone(), ImportListOrder::NewestFirst).await,
        [
            (key(&middle), "Middle".to_string()),
            (crate::CandidateKey::grouping("joined"), "Older".to_string()),
        ]
    );
    assert_eq!(
        listed(joined.clone(), ImportListOrder::OldestFirst).await,
        [
            (crate::CandidateKey::grouping("joined"), "Older".to_string()),
            (key(&middle), "Middle".to_string()),
        ]
    );
    // Joining records no folder as found: only the scanned folders are dated.
    let discovered: Vec<String> = joined
        .read(|sql| {
            Ok(bae_store::statement_rows(
                &sql,
                &crate::tables::folder_scans::test_reads::DiscoveredFoldersParams {},
            )?
            .into_iter()
            .map(|row| row.folder)
            .collect())
        })
        .await
        .unwrap();
    let mut scanned: Vec<String> =
        [&older, &middle, &newest].iter().map(|folder| coven::path_text(&folder.path)).collect();
    scanned.sort();
    assert_eq!(discovered, scanned);
}
