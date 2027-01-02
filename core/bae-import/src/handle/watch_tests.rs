//! Removing a watched folder never waits behind a decision queued on it, and
//! an add that fails watches nothing.

use super::*;
use crate::handle::tests::*;
use bae_util::test_channels::HANG_GUARD;

#[tokio::test]
async fn removing_a_root_queued_behind_a_decision_does_not_deadlock() {
    let (parts, db, temp) = setup_test_import().await;
    let tables = crate::tables::ImportTables::new(db);
    // A row under `Collection`, so the decision the removal races is one the
    // list offers: the release the scan reads from a real album folder.
    let root = temp.path().join("music");
    let folder = root.join("Collection").join("Album");
    temp.create_folder(&folder);
    temp.copy_fixture(
        bae_import_base::test_fixtures::fixtures_dir().join("flac/01 Test Track 1.flac"),
        folder.join("01.flac"),
    );
    let root = crate::watched_path::canonical_absolute_root(&root).unwrap();
    tables.add_watched_import_folder(&root).await.unwrap();
    let handle = parts.start().await.unwrap();
    let mut found = Vec::new();
    crate::folder_scanner::scan_for_candidates_with_decisions(
        root.clone(),
        &crate::folder_scanner::StoredCandidateEdits::none(),
        &crate::folder_scanner::FolderReleaseDecisions::default(),
        &coven::SequentialIds::new(),
        |item| {
            if let crate::folder_scanner::WalkItem::Entry(
                crate::folder_scanner::FolderEntry::Release(item),
            ) = item
            {
                found.push(item);
            }
        },
    )
    .unwrap();
    // The walk finds the release tentative, then settled.
    let item = found.last().expect("the release was found");
    let generation = tables.begin_folder_scan(&root, crate::VolumeKind::Local).await.unwrap();
    crate::store_scan_item(&tables, &bae_diagnostics::Diagnostics::noop(), &root, generation, item)
        .await
        .unwrap()
        .expect("the scan generation is current");
    let key = FolderReleaseDecisionKey {
        watched_folder_path: root.clone(),
        relative_folder: crate::RelativeFolder::test("Collection"),
    };

    let (decision_completion, decision_result) = tokio::sync::oneshot::channel();
    let sent = handle.watcher.send(WatcherCommand::SetFolderReleaseDecision {
        target: (key, FolderReleaseDecision::CombineAsOneRelease),
        completion: decision_completion,
    });
    assert!(sent.is_ok(), "the coordinator is running");

    let removal = handle.remove_watched_folder(root.clone());
    let (decision, removal) =
        tokio::time::timeout(HANG_GUARD, async { tokio::join!(decision_result, removal) })
            .await
            .expect("queued decision and removal deadlocked");

    // Whichever the coordinator reaches first, the decision is answered, and
    // not with success.
    assert!(decision.unwrap().is_err());
    removal.unwrap();
    bae_util::test_spawn::on_blocking_pool(move || handle.stop_and_join()).await;
}

/// An add whose write fails fails to its caller and leaves nothing watched.
#[tokio::test(flavor = "multi_thread")]
async fn an_add_that_fails_leaves_nothing_watched() {
    let (parts, _, tmp) = setup_test_import().await;
    let root = tmp.path().join("watch-root");
    tmp.create_folder(&root);
    crate::tables::ImportTables::fail_every_watched_folder_add_for_test(tmp.path()).await;
    let import_handle = parts.start().await.unwrap();

    import_handle.add_watched_folder(root).await.unwrap_err();

    assert!(import_handle.watched_folders().await.unwrap().is_empty());
    shut_down(import_handle).await;
}
