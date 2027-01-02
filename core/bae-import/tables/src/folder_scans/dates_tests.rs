//! When a folder was found: the dates a scan stores for it, kept across
//! rescans and rewrites, and the list's order by them.

use super::*;
use crate::test_library::*;
use crate::tests::*;
use bae_import_base::folder_scanner::FolderDate;
use bae_store::test_fixtures::fixed_now;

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
    scan_dated_a_b_c(&db, &root).await;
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
    let later_db = rescan_a_b_c_a_day_later(&db, &root).await;
    assert_eq!(dates(&later_db).await, stored);
}

#[tokio::test]
async fn a_rescan_captures_dates_even_when_the_candidate_files_are_unchanged() {
    let (db, _tmp, root) = watched_root().await;
    let tables = crate::ImportTables::new(db.clone());
    let item = scanned(&db, &root, "Album").await;
    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables
        .save_folder_scan_items(
            &root,
            generation,
            vec![crate::FolderEntryToWrite::Release(crate::ScanItemToWrite {
                item: ScanItem::Valid(item),
                seed: crate::ScanItemSeed::Tags(None),
                folder_date: Some(FolderDate::Created(123)),
            })],
            crate::FoundReleases::Leave,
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
