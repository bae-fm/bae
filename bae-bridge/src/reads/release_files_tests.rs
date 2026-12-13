//! A release's files in each order the Storage sheet sorts them by.

use super::*;
use bae_bridge_shared::BridgeReleaseFileOrder;
use bae_records::test_fixtures::aggregate_ordering::*;
use bae_records::test_fixtures::*;
use bae_records::NewReleaseFile;
use bae_store::test_fixtures::query_plan::{unbound_plan_steps, PlanOf};

/// A release's files come back in each order the Storage sheet sorts them
/// by — name, size, or kind, each forward or backward, ties by name and then
/// id — from the read itself, which walks that order's index either way. The
/// read follows a new order or release in place.
#[tokio::test]
async fn release_files_are_read_in_each_order_the_storage_sheet_sorts_by() {
    let (db, tmp) = release_detail_db(bae_app_base::SCHEMA).await;
    for (i, (name, size, mime)) in [
        ("Track 10.flac", 30, "audio/flac"),
        ("cover.jpg", 20, "image/jpeg"),
        ("Track 2.flac", 30, "audio/flac"),
        ("album.cue", 10, "application/x-cue"),
    ]
    .into_iter()
    .enumerate()
    {
        insert_file(
            &db,
            &tmp,
            NewReleaseFile {
                id: bae_util::test_ids::test_uuid(&format!("sorted-file-{i}")),
                release_id: RELEASE_A.to_string(),
                original_filename: name.to_string(),
                content_type: bae_util::content_type::ContentType::from_mime(mime),
                role: bae_records::ReleaseFileRole::Other,
                source_audio: None,
                created_at: time::UtcDateTime::now(),
            },
            size,
        )
        .await;
    }
    let order = |column, descending| BridgeReleaseFileOrder { column, descending };
    let request =
        |order| Some(BridgeReleaseFilesRequest { release_id: RELEASE_A.to_string(), order });
    // The names of the first files the read gives for `asked`.
    async fn names(
        files: &mut coven::ReconfigurableLiveQuery<
            Option<BridgeReleaseFilesRequest>,
            Option<Vec<BridgeFile>>,
            bae_store::DbError,
        >,
        asked: &Option<BridgeReleaseFilesRequest>,
    ) -> Vec<String> {
        loop {
            let event = files.next_inline().await.expect("the read runs");
            if event.request == *asked {
                break event
                    .result
                    .unwrap()
                    .expect("the release exists")
                    .into_iter()
                    .map(|file| file.original_filename)
                    .collect();
            }
        }
    }
    let first = request(order(BridgeReleaseFileColumn::Name, false));
    let mut files = subscribe_release_files(&db);
    files.requests().set(first.clone()).unwrap();
    assert_eq!(
        names(&mut files, &first).await,
        ["album.cue", "cover.jpg", "Track 2.flac", "Track 10.flac"]
    );
    for (column, descending, expected, index) in [
        (
            BridgeReleaseFileColumn::Name,
            true,
            ["Track 10.flac", "Track 2.flac", "cover.jpg", "album.cue"],
            Some("idx_release_files_release_order"),
        ),
        (
            BridgeReleaseFileColumn::Size,
            false,
            ["album.cue", "cover.jpg", "Track 2.flac", "Track 10.flac"],
            None,
        ),
        (
            BridgeReleaseFileColumn::Size,
            true,
            ["Track 10.flac", "Track 2.flac", "cover.jpg", "album.cue"],
            None,
        ),
        (
            BridgeReleaseFileColumn::Kind,
            false,
            ["album.cue", "Track 2.flac", "Track 10.flac", "cover.jpg"],
            Some("idx_release_files_release_kind"),
        ),
        (
            BridgeReleaseFileColumn::Kind,
            true,
            ["cover.jpg", "Track 10.flac", "Track 2.flac", "album.cue"],
            Some("idx_release_files_release_kind"),
        ),
    ] {
        let asked = request(order(column, descending));
        files.requests().set(asked.clone()).unwrap();
        assert_eq!(
            names(&mut files, &asked).await,
            expected,
            "{column:?} descending: {descending}"
        );
        let plan_of = plan_of_order(column, descending);
        let steps = unbound_plan_steps(&db, plan_of).await;
        let plan: Vec<String> = steps.into_iter().map(|step| step.detail).collect();
        match index {
            Some(index) => assert!(
                plan.iter().any(|step| step.contains(index))
                    && !plan.iter().any(|step| step.contains("TEMP B-TREE")),
                "{column:?} descending: {descending} walks {index}: {plan:?}"
            ),
            // Sizes are coven's: the release's few files are found by an
            // index of the release's and sorted by their coven files' sizes.
            None => assert!(
                plan.iter()
                    .any(|step| step.starts_with("SEARCH file USING")
                        && step.contains("release_id=?")),
                "{column:?} descending: {descending} finds the release's files by index: {plan:?}"
            ),
        }
    }
}

/// The plan of the statement that reads a release's files by `column`, in
/// `descending` order or not.
fn plan_of_order(column: BridgeReleaseFileColumn, descending: bool) -> PlanOf {
    match (column, descending) {
        (BridgeReleaseFileColumn::Name, false) => ReleaseFilesByName::SQL,
        (BridgeReleaseFileColumn::Name, true) => ReleaseFilesByNameBackward::SQL,
        (BridgeReleaseFileColumn::Size, false) => ReleaseFilesBySize::SQL,
        (BridgeReleaseFileColumn::Size, true) => ReleaseFilesBySizeBackward::SQL,
        (BridgeReleaseFileColumn::Kind, false) => ReleaseFilesByKind::SQL,
        (BridgeReleaseFileColumn::Kind, true) => ReleaseFilesByKindBackward::SQL,
    }
}
