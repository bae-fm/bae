//! These tests check what the release's storage row shows when a move fails
//! because an original file changed, and what Cancel does then.

use super::*;

/// When a move fails because an original changed, the release's storage row
/// shows Move failed with the file's name, and the row sorts first. The
/// row's Cancel (the release's transition cancel) ends the move, and the row
/// then shows the release as stored on this device only.
#[tokio::test]
async fn a_failed_move_shows_on_the_storage_row_until_cancelled() {
    use crate::manager::listed_releases_tests::listed_releases;
    use bae_views::fragments::StoragePlace;
    let (manager, temp, release, _file_id) = queued_upload_fixture("failed-row").await;
    let other = insert_local_release_with_files(
        manager.library.records(),
        &temp,
        "other",
        "Another Album",
        &[("b.flac", b"b")],
    )
    .await;
    temp.write("failed-row/a.flac", b"changed after the move");
    manager.library.transfers().drain_uploads_expecting_work().await.unwrap();
    // Each release's place and the file whose changed original failed its
    // move, by release.
    let statuses = || async {
        listed_releases(manager.library.manager())
            .await
            .into_iter()
            .map(|listed| (listed.id, listed.place, listed.failed_move_file))
            .collect::<std::collections::BTreeSet<_>>()
    };
    assert_eq!(
        statuses().await,
        std::collections::BTreeSet::from([
            (release.id.clone(), StoragePlace::Failed, Some("a.flac".to_string())),
            (other.id.clone(), StoragePlace::OnOneDevice, None),
        ]),
        "the failed move names its file"
    );
    manager.library.transfers().cancel_release_transition(&release.id).await.unwrap();
    let rested = statuses().await;
    assert_eq!(rested.len(), 2);
    assert!(
        rested.iter().all(|(_, place, file)| *place == StoragePlace::OnOneDevice && file.is_none()),
        "both releases are stored on this device only: {rested:?}"
    );
}

/// bae reads the failed move and the changed file's name from the move's
/// pending record in one query. The storage row names the file while the
/// record exists, and names no file after Cancel deletes the record. A
/// changed original fails the move, so the row names no missing original.
#[tokio::test]
async fn a_failed_moves_storage_row_names_the_file_its_pending_record_names() {
    let (manager, temp, release, _file_id) = queued_upload_fixture("failed-file").await;
    let library = manager.library.manager();
    let transfers = manager.library.transfers();
    let stored = || stored_move_files(library, &release.id);
    assert_eq!(stored().await, (None, None));
    temp.write("failed-file/a.flac", b"changed after the move");
    transfers.drain_uploads_expecting_work().await.unwrap();
    assert_eq!(stored().await, (Some("a.flac".to_string()), None));
    transfers.cancel_release_transition(&release.id).await.unwrap();
    assert_eq!(stored().await, (None, None));
}

/// Moving a selection moves each release in a write of its own. A release
/// whose earlier move failed is still in that move, so coven refuses to move
/// it again: the other releases move, and the outcome names that release with
/// coven's reason.
#[tokio::test]
async fn a_release_in_a_failed_move_is_named_and_the_rest_of_the_selection_moves() {
    let (manager, temp, failed, _file_id) = queued_upload_fixture("failed").await;
    let library = manager.library.manager();
    let transfers = manager.library.transfers();
    temp.write("failed/a.flac", b"changed after the move");
    transfers.drain_uploads_expecting_work().await.unwrap();
    let first = insert_local_release_with_files(
        manager.library.records(),
        &temp,
        "first",
        "First Album",
        &[("b.flac", b"b")],
    )
    .await;
    let last = insert_local_release_with_files(
        manager.library.records(),
        &temp,
        "last",
        "Last Album",
        &[("c.flac", b"c")],
    )
    .await;

    let outcome = transfers
        .upload_releases(&[first.id.clone(), failed.id.clone(), last.id.clone()])
        .await
        .expect("the selection returns each release's outcome");

    let bae_transfers::UploadReleasesOutcome::Partial { receipt: Some(receipt), refusals } =
        outcome
    else {
        panic!("the other two releases move and the one in a failed move does not");
    };
    assert_eq!(receipt.release_ids, vec![first.id.clone(), last.id.clone()]);
    let [refusal] = refusals.as_slice() else {
        panic!("one release is refused: {refusals:?}");
    };
    assert_eq!(refusal.release_id, failed.id);
    let bae_diagnostics::UiError::Diagnostic { detail, .. } = &refusal.error;
    assert!(detail.contains(" is in move "), "the refusal gives coven's reason: {detail}");
    for release in [&first, &last] {
        assert_eq!(moving_file_count(library, &release.id).await, 1);
    }
}
