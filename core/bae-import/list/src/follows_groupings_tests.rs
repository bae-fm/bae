//! Releases read from several folders picked together: what their grouping
//! places, and the folders it takes in.

use crate::placement::tests::*;
use crate::tests::*;
use bae_import_base::folder_scanner::ScanItem;
use bae_import_base::watched_path::host_root;
use bae_import_tables::release_groupings::support::{scanned_over, stored};

/// The folders a grouping takes in leave the list while the grouping stands,
/// and the grouping's release, shown as its first folder by the draft the
/// combine writes, is dated by the earliest of them.
#[tokio::test]
async fn a_grouping_takes_its_folders_out_and_is_dated_by_the_earliest() {
    let lib = Library::over(crate::TEST_SCHEMA).await;
    lib.run(lib.scan_dated("Disc 1", 100) + lib.scan_dated("Disc 2", 200)).await;
    assert_eq!(
        lib.moved(lib.combine(&["Disc 1", "Disc 2"], "Discs")).await,
        moves([
            (lib.release("Disc 1"), None),
            (lib.release("Disc 2"), None),
            (
                lib.grouped_release("Discs"),
                Some(found("Disc 1").dated(100).shown("Disc 1", Some("")))
            ),
        ])
    );
    assert_eq!(
        lib.moved(lib.scan_dated("Disc 1", 500)).await,
        moves([(
            lib.grouped_release("Discs"),
            Some(found("Disc 1").dated(200).shown("Disc 1", Some("")))
        )])
    );
}

/// A grouping's release is skipped by its grouping, and one that cannot be
/// worked on as it stands, a folder it takes in gone, is Found's import
/// error.
#[tokio::test]
async fn a_grouping_skips_and_blocks_its_release() {
    let lib = Library::over(crate::TEST_SCHEMA).await;
    lib.run(lib.scan("Disc 1") + lib.scan("Disc 2") + lib.combine(&["Disc 1", "Disc 2"], "Discs"))
        .await;
    assert_eq!(
        lib.moved(lib.grouping_skipped("Discs", true)).await,
        moves([(
            lib.grouped_release("Discs"),
            Some(found("Disc 1").on("skipped").shown("Disc 1", Some("")))
        )])
    );
    assert_eq!(
        lib.moved(lib.grouping_skipped("Discs", false) + lib.unscan("Disc 1")).await,
        moves([(
            lib.grouped_release("Discs"),
            Some(found("Disc 1").state("import_error").shown("Disc 1", Some("")))
        )])
    );
}

/// Undoing a grouping takes its release out and gives its folders back.
#[tokio::test]
async fn undoing_a_grouping_gives_its_folders_back() {
    let lib = Library::over(crate::TEST_SCHEMA).await;
    lib.run(lib.scan("Disc 1") + lib.scan("Disc 2") + lib.combine(&["Disc 1", "Disc 2"], "Discs"))
        .await;
    assert_eq!(
        lib.moved(lib.separate("Discs")).await,
        moves([
            (lib.release("Disc 1"), Some(found("Disc 1"))),
            (lib.release("Disc 2"), Some(found("Disc 2"))),
            (lib.grouped_release("Discs"), None),
        ])
    );
}

/// A release a grouping takes in that goes away leaves the grouping's release
/// as it was last built, saying why it cannot be imported, until the release
/// comes back or the grouping is undone.
#[tokio::test]
async fn a_grouping_missing_one_of_its_releases_says_so_and_can_be_undone() {
    let (db, _temp, members) = scanned_over(crate::TEST_SCHEMA, &["Volume A", "Volume B"]).await;
    let import_list = crate::ImportList::new(db.clone());
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let root = host_root("/music");
    tables
        .combine_releases(
            bae_import_base::CandidateKey::grouping("test"),
            members.clone(),
            bae_import_tables::FoundReleases::Leave,
        )
        .await
        .unwrap();

    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables
        .save_folder_scan_item(&root, generation, &ScanItem::Valid(members[0].clone()))
        .await
        .unwrap();
    tables.finish_folder_scan(&root, generation, None).await.unwrap();

    let error = tables
        .load_release_candidate(&bae_import_base::CandidateKey::grouping("test"))
        .await
        .unwrap()
        .expect_err("a grouping missing a release cannot be worked on");
    assert!(error.to_string().contains("Volume B"), "{error}");
    let detail = import_list
        .load_import_candidate(&bae_import_base::CandidateKey::grouping("test"))
        .await
        .unwrap()
        .expect("the release is still listed");
    assert!(!detail.actionable);
    assert!(
        detail.live.row.actions.contains(&bae_import_base::CandidateAction::Separate),
        "a grouping that cannot be worked on is still read apart again"
    );

    let (returned, _) = tables
        .separate_picked_grouping(
            &bae_import_base::CandidateKey::grouping("test"),
            bae_import_tables::FoundReleases::Leave,
        )
        .await
        .unwrap();
    assert_eq!(returned, vec![ScanItem::Valid(members[0].clone())]);
    assert!(stored(&db, &bae_import_base::CandidateKey::grouping("test")).await.is_none());
}
