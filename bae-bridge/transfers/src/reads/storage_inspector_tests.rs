//! The Storage Manager inspector's read of the one release the list has among
//! the selected ones, and its file details.

use super::*;
use crate::types::{BridgeDownloadState, BridgeOutputKind, BridgeStorageFilter};
use bae_app_base::test_libraries::{
    connect_storage, insert_local_release_with_files, insert_release_with_queued_uploads,
    storage_library, TestLibrary,
};
use bae_records::test_fixtures::aggregate_ordering::{
    insert_files_out_of_natural_order, release_detail_db, FILES_IN_NATURAL_ORDER,
};
use bae_records::test_fixtures::storage_listing::{write_library, RELEASE_EARLY, RELEASE_LATE};
use bae_records::test_fixtures::*;
use bae_store::test_fixtures::query_plan::query_plan;
use bae_transfers::ReleaseQueueEntry;
use bae_transfers::{DownloadRequest, Downloads, OutputKind, OutputRequest, Outputs};
use bae_util::test_files::TestFolder;
use std::sync::Arc;

/// A library with cloud storage, its uploads paused.
async fn cloud_library() -> (TestLibrary, Arc<coven::MemoryStorage>, TestFolder) {
    let folder = TestFolder::new();
    let (library, storage) = storage_library(
        folder.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    connect_storage(library.manager(), library.store(), &storage).await;
    (library, storage, folder)
}

fn download(release_id: &str) -> ReleaseQueueEntry<DownloadRequest> {
    ReleaseQueueEntry {
        release_id: release_id.to_string(),
        created_at: 7,
        payload: DownloadRequest::Pin,
    }
}

fn export(release_id: &str) -> ReleaseQueueEntry<OutputRequest> {
    ReleaseQueueEntry {
        release_id: release_id.to_string(),
        created_at: 3,
        payload: OutputRequest { target_dir: "/exports".into(), kind: OutputKind::Export },
    }
}

type Inspector = coven::ReconfigurableLiveQuery<
    Option<BridgeStorageInspectorRequest>,
    Option<BridgeStorageInspector>,
    bae_store::DbError,
>;

/// The request for the releases `selected` in the list of every release.
fn selecting(selected: &[&str]) -> BridgeStorageInspectorRequest {
    BridgeStorageInspectorRequest {
        filter: BridgeStorageFilter::All,
        search: String::new(),
        selected: selected.iter().map(|id| id.to_string()).collect(),
    }
}

/// The first value `inspector` gives from now that `accept` takes.
async fn shown_until(
    inspector: &mut Inspector,
    accept: impl Fn(&BridgeStorageInspector) -> bool,
) -> BridgeStorageInspector {
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        loop {
            let event = inspector.next_inline().await.expect("the inspector's read runs");
            if let Some(value) = event.result.unwrap().filter(|value| accept(value)) {
                break value;
            }
        }
    })
    .await
    .expect("the inspector's read gives the expected value")
}

async fn shown(store: &Store, release_id: &str) -> BridgeStorageInspector {
    let mut inspector = subscribe_storage_inspector(store, Some(selecting(&[release_id])));
    shown_until(&mut inspector, |_| true).await
}

/// What `inspector` answers for `request`, once it is set to it.
async fn answer_for(
    inspector: &mut Inspector,
    request: BridgeStorageInspectorRequest,
) -> Option<BridgeStorageInspector> {
    inspector.requests().set(Some(request.clone())).expect("the query is open");
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        loop {
            let event = inspector.next_inline().await.expect("the query stays open");
            if event.request.as_ref() == Some(&request) {
                break event.result.unwrap();
            }
        }
    })
    .await
    .expect("the inspector's read answers the request")
}

/// A release with a file waiting to upload, pinned and exported while it
/// waits, shows each queue's entry, downloads first, then exports, then the
/// upload, which names the release's album and its files' count and size.
#[tokio::test]
async fn each_queue_shows_the_releases_entry_and_the_upload_names_it() {
    let (library, _storage, folder) = cloud_library().await;
    let release = insert_release_with_queued_uploads(
        &library,
        &folder,
        "queued",
        "Album Title",
        &[("a.flac", &vec![b'a'; 1000])],
    )
    .await;
    let store = library.store();
    let downloads = Downloads::new(store.clone());
    downloads.set_paused(true).await.unwrap();
    downloads.enqueue_all(vec![download(&release.id)]).await.unwrap();
    let outputs = Outputs::new(store.clone());
    outputs.set_paused(true).await.unwrap();
    outputs.enqueue_all(vec![export(&release.id)]).await.unwrap();

    let inspector = shown(store, &release.id).await;

    let [BridgeStorageInspectorTransfer::Download { operation: pin, .. }, BridgeStorageInspectorTransfer::Output { operation: export }, BridgeStorageInspectorTransfer::Upload { release: inspected, .. }] =
        inspector.transfers.as_slice()
    else {
        panic!("each queue holds the release: {:?}", inspector.transfers);
    };
    assert_eq!(pin.release_id, release.id);
    assert_eq!(pin.state, BridgeDownloadState::Queued);
    assert_eq!(export.release_id, release.id);
    assert_eq!(export.target_dir, "/exports");
    assert_eq!(export.kind, BridgeOutputKind::Export);
    assert_eq!(inspected.id, release.id);
    assert_eq!(
        (inspected.title.as_str(), inspected.file_count, inspected.total_size),
        ("Album Title", 1, 1000)
    );
    assert!(inspector.has_files);
}

/// An export and save queue entry that saves shows its preset's name.
#[tokio::test]
async fn a_queued_save_names_its_preset() {
    let (db, _tmp) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    seed_person_album_release(&db).await;
    let preset = bae_preferences::SaveSettings::default().presets.remove(0);
    let save = OutputKind::Save {
        preset: preset.clone(),
        filename_pattern: bae_preferences::NamePattern::new(vec![
            bae_preferences::NamePiece::Value(bae_preferences::SaveFilenameValue::Artist),
        ]),
        folder_pattern: bae_preferences::NamePattern::new(vec![bae_preferences::NamePiece::Value(
            bae_preferences::SaveFolderValue::Album,
        )]),
        extras: bae_preferences::SaveExtras {
            embed_cover: false,
            cover_file: false,
            loudness_tags: false,
        },
    };
    Outputs::new(db.clone())
        .enqueue_all(vec![ReleaseQueueEntry {
            release_id: RELEASE_A.to_string(),
            created_at: 3,
            payload: OutputRequest { target_dir: "/exports".into(), kind: save },
        }])
        .await
        .unwrap();

    let inspector = shown(&db, RELEASE_A).await;

    let [BridgeStorageInspectorTransfer::Output { operation }] = inspector.transfers.as_slice()
    else {
        panic!("only the export queue holds the release: {:?}", inspector.transfers);
    };
    assert_eq!(operation.kind, BridgeOutputKind::Save { preset_name: preset.name });
}

/// A release no queue holds has its files and no transfers.
#[tokio::test]
async fn a_release_no_queue_holds_has_no_transfers() {
    let (library, _storage, folder) = cloud_library().await;
    let release = insert_local_release_with_files(
        library.records(),
        &folder,
        "resting",
        "Album Title",
        &[("a.flac", b"a")],
    )
    .await;

    let inspector = shown(library.store(), &release.id).await;

    assert!(inspector.transfers.is_empty());
    assert_eq!(inspector.files.len(), 1);
}

/// A release whose move failed because an original changed shows the failed
/// move with the file's name and the error behind it, and marks that file's
/// original changed; cancelling the move ends both.
#[tokio::test]
async fn a_failed_move_shows_with_its_changed_file_until_cancelled() {
    let (library, _storage, folder) = cloud_library().await;
    let release = insert_release_with_queued_uploads(
        &library,
        &folder,
        "failed",
        "Album Title",
        &[("a.flac", &vec![b'a'; 1000])],
    )
    .await;
    folder.write("failed/a.flac", b"changed after the move");
    library.transfers().drain_uploads_expecting_work().await.unwrap();
    let mut inspector =
        subscribe_storage_inspector(library.store(), Some(selecting(&[&release.id])));

    let failed = shown_until(&mut inspector, |_| true).await;

    let [BridgeStorageInspectorTransfer::MoveFailed { failure, release: inspected }] =
        failed.transfers.as_slice()
    else {
        panic!("the failed move is the release's only transfer: {:?}", failed.transfers);
    };
    assert_eq!(failure.changed, "a.flac");
    assert_eq!(
        (inspected.title.as_str(), inspected.file_count, inspected.total_size),
        ("Album Title", 1, 1000)
    );
    assert!(failure.detail.is_some(), "the move's error is shown");
    assert_eq!(
        failed.files.iter().map(|file| file.problem).collect::<Vec<_>>(),
        vec![Some(BridgeFileProblem::OriginalChanged)]
    );
    library.transfers().cancel_release_transition(&release.id).await.unwrap();
    let cancelled = shown_until(&mut inspector, |value| value.transfers.is_empty()).await;
    assert_eq!(cancelled.files.iter().map(|file| file.problem).collect::<Vec<_>>(), vec![None]);
}

/// An upload waits for a file whose original is gone, and the inspector names
/// that file.
#[tokio::test]
async fn an_upload_waiting_for_a_missing_original_names_the_file() {
    let (library, _storage, folder) = cloud_library().await;
    let release = insert_release_with_queued_uploads(
        &library,
        &folder,
        "waiting",
        "Album Title",
        &[("a.flac", &vec![b'a'; 1000])],
    )
    .await;
    folder.remove("waiting/a.flac");
    library.transfers().drain_uploads_expecting_work().await.unwrap();

    let inspector = shown(library.store(), &release.id).await;

    assert_eq!(inspector.waiting_file.as_deref(), Some("a.flac"));
}

fn original_record(failure: coven::FileSourceFailure) -> coven::PendingRecord {
    coven::PendingRecord::new(
        coven::PendingSubject::Connection,
        coven::PendingReason::Original { failure, path: "/music/a.flac".into() },
    )
}

/// A file whose move found its original missing, or changed, shows it as its
/// problem, and so does one whose original the computer that keeps the library
/// can't read; a file with no such record shows none.
#[test]
fn a_file_shows_what_is_wrong_with_its_original() {
    use bae_bridge_shared::BridgeOriginalProblem;
    let moved = |failure| problem(Some(original_record(failure)), None).unwrap();
    assert_eq!(moved(coven::FileSourceFailure::Missing), Some(BridgeFileProblem::OriginalMissing));
    assert_eq!(moved(coven::FileSourceFailure::Changed), Some(BridgeFileProblem::OriginalChanged));
    assert_eq!(
        problem(None, Some("PermissionDenied".to_string())).unwrap(),
        Some(BridgeFileProblem::Unavailable { problem: BridgeOriginalProblem::PermissionDenied })
    );
    assert_eq!(problem(None, None).unwrap(), None);
}

/// The inspector's read holds the sole release's entry in each queue and
/// nothing of another release's, and leaves out a selected release the library
/// does not hold.
#[tokio::test]
async fn the_inspectors_read_holds_the_releases_own_entries() {
    let (db, _tmp) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    seed_person_album_release(&db).await;
    Downloads::new(db.clone())
        .enqueue_all(vec![download(RELEASE_A), download(RELEASE_B)])
        .await
        .unwrap();
    Outputs::new(db.clone()).enqueue_all(vec![export(RELEASE_B)]).await.unwrap();

    let mut live = subscribe_storage_inspector(&db, None);
    let unheld = answer_for(&mut live, selecting(&[RELEASE_B])).await;
    assert_eq!(unheld, None, "the library holds no RELEASE_B");

    let read = answer_for(&mut live, selecting(&[RELEASE_A, RELEASE_B])).await;
    let read = read.expect("the list has RELEASE_A alone of the two");
    assert_eq!(read.release_id, RELEASE_A);
    let [BridgeStorageInspectorTransfer::Download { operation, .. }] = read.transfers.as_slice()
    else {
        panic!("only RELEASE_A's download is queued: {:?}", read.transfers);
    };
    assert_eq!(operation.release_id, RELEASE_A);
    assert!(!read.has_files, "RELEASE_A has no files");
}

/// The inspector's read answers a release when the list has exactly one of the
/// selected ones, under its filter and its search, and none otherwise.
#[tokio::test]
async fn the_inspector_reads_the_sole_release_the_list_has() {
    let (db, _tmp) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    write_library(&test_records(&db)).await;
    let mut live = subscribe_storage_inspector(&db, None);
    let mut release_of = async |request: BridgeStorageInspectorRequest| {
        answer_for(&mut live, request).await.map(|inspector| inspector.release_id)
    };

    assert_eq!(release_of(selecting(&[RELEASE_EARLY])).await.as_deref(), Some(RELEASE_EARLY));
    assert_eq!(release_of(selecting(&[RELEASE_EARLY, RELEASE_LATE])).await, None);
    assert_eq!(release_of(selecting(&[])).await, None);
    let filtered_out = BridgeStorageInspectorRequest {
        filter: BridgeStorageFilter::Remote,
        ..selecting(&[RELEASE_EARLY])
    };
    assert_eq!(release_of(filtered_out).await, None, "the Cloud list lacks a local release");
    let searched_out = BridgeStorageInspectorRequest {
        search: "no such words".to_string(),
        ..selecting(&[RELEASE_EARLY])
    };
    assert_eq!(release_of(searched_out).await, None, "the search lists no release");
    assert_eq!(
        release_of(selecting(&[RELEASE_LATE, "no-such-release"])).await.as_deref(),
        Some(RELEASE_LATE),
        "a selected release the list lacks is left out"
    );
}

/// A selected release that leaves the list, as one that finishes uploading
/// leaves the Local list, leaves the inspector.
#[tokio::test]
async fn a_release_that_leaves_the_list_leaves_the_inspector() {
    let (library, _storage, folder) = cloud_library().await;
    let release = insert_release_with_queued_uploads(
        &library,
        &folder,
        "leaving",
        "Album Title",
        &[("a.flac", &vec![b'a'; 1000])],
    )
    .await;
    let local = BridgeStorageInspectorRequest {
        filter: BridgeStorageFilter::Local,
        ..selecting(&[&release.id])
    };
    let mut inspector = subscribe_storage_inspector(library.store(), Some(local));
    let uploading = shown_until(&mut inspector, |_| true).await;
    assert_eq!(uploading.release_id, release.id);

    library.transfers().drain_uploads_expecting_work().await.unwrap();

    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        loop {
            let event = inspector.next_inline().await.expect("the inspector's read runs");
            if event.result.unwrap().is_none() {
                break;
            }
        }
    })
    .await
    .expect("the uploaded release leaves the Local list's inspector");
}

/// The inspector's file details read the one file they show by its id, and
/// read nothing for an id the library holds no file for.
#[tokio::test]
async fn the_file_details_read_the_file_by_its_id() {
    let (db, tmp) = release_detail_db(bae_app_base::SCHEMA).await;
    insert_files_out_of_natural_order(&db, &tmp).await;
    let cover = bae_util::test_ids::test_uuid("ordering-file-1");

    let mut live = subscribe_storage_file(&db, Some(cover.clone()));
    let read = live.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(read.map(|file| file.original_filename), Some("cover.jpg".to_string()));

    live.requests().set(Some("no-such-file".to_string())).expect("the query is open");
    let read = loop {
        let event = live.next_inline().await.expect("the query stays open");
        if event.request.as_deref() == Some("no-such-file") {
            break event.result.unwrap();
        }
    };
    assert!(read.is_none(), "the library holds no such file");
}

/// A queued move to this device marks each file of the selected release.
#[tokio::test]
async fn a_queued_move_to_this_device_marks_each_file() {
    let (db, tmp) = release_detail_db(bae_app_base::SCHEMA).await;
    insert_files_out_of_natural_order(&db, &tmp).await;
    Downloads::new(db.clone())
        .enqueue_all(vec![ReleaseQueueEntry {
            payload: DownloadRequest::MoveToThisDevice { target_dir: tmp.path().to_owned() },
            ..download(RELEASE_A)
        }])
        .await
        .unwrap();

    let inspector = shown(&db, RELEASE_A).await;

    assert!(inspector.has_files);
    assert_eq!(
        inspector.files.iter().map(|file| file.download.clone()).collect::<Vec<_>>(),
        vec![
            Some(BridgeFileDownload::Waiting { kind: BridgeDownloadKind::MoveToThisDevice });
            FILES_IN_NATURAL_ORDER.len()
        ]
    );
}

/// The read of the inspector's files walks the index of the release's files in
/// their natural order, with their downloads and uploads, and sorts nothing.
#[tokio::test]
async fn the_files_read_walks_the_releases_order_index() {
    let (db, tmp) = release_detail_db(bae_app_base::SCHEMA).await;
    insert_files_out_of_natural_order(&db, &tmp).await;

    let selected = serde_json::to_string(&[RELEASE_A]).unwrap();
    let plan = query_plan(&db, InspectedFilesParams { selected, stored: None, search: None }).await;

    assert!(
        plan.iter().any(|step| step.contains("USING INDEX idx_release_files_release_order"))
            && !plan.iter().any(|step| step.contains("TEMP B-TREE") && step.contains("ORDER BY")),
        "the inspector's files walk the release's order index without sorting: {plan:?}"
    );
}
