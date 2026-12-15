//! When a folder was found: the dates a scan stores for it, kept across
//! rescans and rewrites, and the list's order by them.

use super::*;
use crate::folder_scanner::FolderDate;
use crate::tables::test_library::*;
use crate::tables::tests::*;
use bae_store::test_fixtures::fixed_now;
use coven::FixedClock;
use std::sync::Arc;

async fn dates(db: &Store) -> Vec<(String, i64, Option<i64>, Option<String>)> {
    db.read(|sql| {
        Ok(bae_store::statement_rows(&sql, &super::super::test_reads::CandidateDatesParams {})?
            .into_iter()
            .map(|row| (row.name, row.first_seen_at, row.source_date, row.source_date_kind))
            .collect())
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn stored_dates_survive_candidate_replacement() {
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
    let stored = dates(&db).await;
    assert_eq!(
        stored,
        vec![
            ("A".into(), fixed_now().unix_timestamp_millis(), Some(100), Some("created".into())),
            (
                "B".into(),
                fixed_now().unix_timestamp_millis(),
                Some(200),
                Some("added_to_directory".into())
            ),
            ("C".into(), fixed_now().unix_timestamp_millis(), None, None),
        ]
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
    assert_eq!(dates(&later_db).await, stored);
}

#[tokio::test]
async fn a_rescan_captures_dates_even_when_the_candidate_files_are_unchanged() {
    let (db, _tmp, root) = watched_root().await;
    let tables = crate::tables::ImportTables::new(db.clone());
    let item = scanned(&db, &root, "Album").await;
    let generation = tables.begin_folder_scan(&root, crate::VolumeKind::Local).await.unwrap();
    tables
        .save_folder_scan_items(
            &root,
            generation,
            vec![crate::tables::FolderEntryToWrite::Release(crate::tables::ScanItemToWrite {
                item: ScanItem::Valid(item),
                seed: crate::tables::ScanItemSeed::Tags(None),
                folder_date: Some(FolderDate::Created(123)),
            })],
        )
        .await
        .unwrap();
    assert_eq!(
        dates(&db).await,
        vec![(
            "Album".into(),
            fixed_now().unix_timestamp_millis(),
            Some(123),
            Some("created".into())
        )]
    );
}
