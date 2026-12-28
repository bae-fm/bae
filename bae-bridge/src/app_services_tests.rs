use super::*;
use bae_app_base::test_libraries::{SeededReleaseLibrary, SEEDED_RELEASE_ID};
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;

/// Build a real `AppServices` — library manager, actor-backed playback,
/// and (natively) the import/identify/extraction trio — through the step
/// `bootstrap` starts them with on desktop, seeded with one release of
/// `track_count` tracks, none with an audio file.
async fn seeded_app_services(track_count: usize) -> (AppServices, TestFolder) {
    let SeededReleaseLibrary { library, folder, .. } =
        bae_app_base::test_libraries::seeded_release_library(track_count).await;
    let services =
        crate::test_services::start_services(&library).await.expect("the services start");

    (services, folder)
}

/// The transfers area's service over `services`' library.
fn transfers_services(services: &AppServices) -> bae_bridge_transfers::TransfersServices {
    bae_bridge_transfers::TransfersServices::new(services.library.clone())
}

/// The storage inspector's request for the release `release_id`, selected in
/// the list of every release.
#[cfg(desktop)]
fn inspecting(release_id: &str) -> bae_bridge_transfers::BridgeStorageInspectorRequest {
    bae_bridge_transfers::BridgeStorageInspectorRequest {
        filter: bae_bridge_transfers::BridgeStorageFilter::All,
        search: String::new(),
        selected: vec![release_id.to_string()],
    }
}

/// Wait until the storage inspector, set to one release, shows its export
/// entry as `matches` looks for.
#[cfg(desktop)]
async fn inspected_export_until(
    inspector: &bae_bridge_shared::live_reads::LiveDetail<
        bae_bridge_transfers::BridgeStorageInspector,
        bae_bridge_transfers::BridgeStorageInspectorRequest,
    >,
    matches: impl Fn(&bae_bridge_transfers::BridgeOutputOp) -> bool,
) -> bae_bridge_transfers::BridgeOutputOp {
    use bae_bridge_transfers::BridgeStorageInspectorTransfer as StorageInspectorTransfer;
    loop {
        let snapshot = tokio::time::timeout(HANG_GUARD, inspector.next())
            .await
            .expect("the inspector delivers")
            .expect("the inspector reads");
        let Some(value) = snapshot.value else {
            continue;
        };
        for transfer in value.transfers {
            if let StorageInspectorTransfer::Output { operation, .. } = transfer {
                if matches(&operation) {
                    return operation;
                }
            }
        }
    }
}

/// A queued export names its release by id only, so an album title edited
/// while it waits shows on its row: the inspector's read delivers the row
/// with the new title, and a fresh read of the queue agrees.
#[cfg(desktop)]
#[tokio::test(flavor = "multi_thread")]
async fn a_queued_release_shows_its_title_as_edited_while_it_waits() {
    let (services, temp_dir) = seeded_app_services(1).await;
    let release_id = SEEDED_RELEASE_ID;
    let transfers = services.library.transfers();
    let editor = &services.library.release_editor();
    transfers.set_outputs_paused(true).await.unwrap();
    transfers.enqueue_export(release_id, temp_dir.path().join("export-out")).await.unwrap();

    let inspector = transfers_services(&services).subscribe_storage_inspector();
    inspector.set(Some(inspecting(release_id))).unwrap();
    let queued = inspected_export_until(&inspector, |row| row.release.is_some()).await;
    let release = queued.release.as_ref().unwrap();
    assert_eq!(release.title, "Album Title");
    assert_eq!(queued.file_count, 0);
    assert_eq!(queued.release_id, release_id);

    editor
        .apply_release_metadata_user_edit(
            release_id,
            &bae_import::ReleaseMetadataEdit {
                album_title: "Renamed Album".to_string(),
                album_person_assignments: vec![bae_import::Credited::plain(
                    bae_import::PersonAssignment::Picked {
                        credit_name: None,
                        artist: bae_records::ExistingPerson {
                            person_id: bae_app_base::test_libraries::seeded_artist_id(),
                            name: "Test Artist".to_string(),
                            sort_name: None,
                            musicbrainz_artist_id: None,
                            discogs_artist_id: None,
                        },
                    },
                )],
                album_year: None,
                pressing: Default::default(),
                tracks: vec![bae_import::TrackUserEdit {
                    title: "Track 0".to_string(),
                    person_assignments: bae_import::TrackPersonAssignments::AlbumPeople,
                    file: None,
                }],
            },
        )
        .await
        .unwrap();

    inspected_export_until(&inspector, |row| {
        row.release.as_ref().is_some_and(|release| release.title == "Renamed Album")
    })
    .await;
    let read = services.library.transfers().output_snapshot().await.unwrap();
    assert_eq!(
        read.rows[0].release.as_ref().map(|release| release.title.as_str()),
        Some("Renamed Album")
    );
    assert!(read.paused);
}

/// The inspector reads the release it is set to in core: its entry in each
/// queue, and nothing of a release the library does not hold.
#[cfg(desktop)]
#[tokio::test(flavor = "multi_thread")]
async fn the_storage_inspector_reads_the_release_it_is_set_to() {
    use bae_bridge_transfers::BridgeStorageInspectorTransfer as StorageInspectorTransfer;
    let (services, temp_dir) = seeded_app_services(1).await;
    let release_id = SEEDED_RELEASE_ID;
    let transfers = services.library.transfers();
    transfers.set_outputs_paused(true).await.unwrap();
    transfers.enqueue_export(release_id, temp_dir.path().join("export-out")).await.unwrap();

    let inspector = transfers_services(&services).subscribe_storage_inspector();
    inspector.set(Some(inspecting(release_id))).unwrap();
    let next = || async {
        tokio::time::timeout(HANG_GUARD, inspector.next())
            .await
            .expect("the inspector delivers")
            .expect("the inspector reads")
    };
    let shown = loop {
        let snapshot = next().await;
        assert_eq!(snapshot.id, Some(inspecting(release_id)));
        let value = snapshot.value.expect("the library holds the release");
        if !value.transfers.is_empty() {
            break value;
        }
    };
    let [StorageInspectorTransfer::Output { operation }] = shown.transfers.as_slice() else {
        panic!("only the export queue holds the release: {:?}", shown.transfers);
    };
    assert_eq!(operation.release_id, release_id);
    assert!(shown.files.is_empty(), "the seeded release has no files");

    let missing = "f0a5c8e2-7d61-4b9e-a3c4-1e2d3f4a5b6c";
    inspector.set(Some(inspecting(missing))).unwrap();
    let gone = next().await;
    assert_eq!(gone.id, Some(inspecting(missing)));
    assert!(gone.value.is_none(), "no such release");
}

/// Closing the library ends the task behind a subscription its holder still
/// keeps before the store closes: the subscription ends, and never hears from
/// the closed store.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn closing_the_library_ends_a_held_subscriptions_task_before_its_store_closes() {
    let (services, _temp_dir) = seeded_app_services(3).await;
    let values = transfers_services(&services).subscribe_download_counts();
    tokio::time::timeout(HANG_GUARD, values.next())
        .await
        .expect("the download counts subscription delivers")
        .expect("the download counts resolve");

    services.library.close().await.unwrap();

    let ended =
        tokio::time::timeout(HANG_GUARD, values.next()).await.expect("the subscription ends");
    assert!(
        matches!(ended, Err(bae_store::live_query::LiveQueryError::Cancelled)),
        "the subscription heard from the closed store: {ended:?}"
    );
}

/// A live read its holder still keeps ends with the library the same way,
/// before the store closes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn closing_the_library_ends_a_held_live_read_before_its_store_closes() {
    let (services, _temp_dir) = seeded_app_services(3).await;
    let head =
        bae_bridge_albums::AlbumsServices::new(services.library.clone()).subscribe_album_head();
    head.set(Some(SEEDED_RELEASE_ID.to_string())).unwrap();
    tokio::time::timeout(HANG_GUARD, head.next())
        .await
        .expect("the album head delivers")
        .expect("the album head resolves");

    services.library.close().await.unwrap();

    // Values sent before the close may still be waiting to be read.
    loop {
        match tokio::time::timeout(HANG_GUARD, head.next()).await.expect("the live read ends") {
            Ok(_) => {}
            Err(bae_store::live_query::LiveQueryError::Query(error)) => {
                panic!("the live read heard from the closed store: {error}")
            }
            Err(bae_store::live_query::LiveQueryError::Cancelled) => break,
        }
    }
}

/// The Storage sheet's read of a release's files answers the request it is
/// set to, naming it: the release's files in the order asked for, and none
/// for a release the library does not hold.
#[cfg(desktop)]
#[tokio::test(flavor = "multi_thread")]
async fn the_release_files_read_answers_the_request_it_is_set_to() {
    use bae_bridge_albums::{
        BridgeReleaseFileColumn, BridgeReleaseFileOrder, BridgeReleaseFilesRequest,
    };
    let (services, _temp_dir) = seeded_app_services(1).await;
    let files =
        bae_bridge_albums::AlbumsServices::new(services.library.clone()).subscribe_release_files();
    let request = |release_id: &str| BridgeReleaseFilesRequest {
        release_id: release_id.to_string(),
        order: BridgeReleaseFileOrder { column: BridgeReleaseFileColumn::Size, descending: true },
    };
    let answer = |asked: BridgeReleaseFilesRequest| {
        let files = &files;
        async move {
            files.set(Some(asked.clone())).unwrap();
            tokio::time::timeout(HANG_GUARD, async {
                loop {
                    let snapshot = files.next().await.expect("the read runs");
                    if snapshot.request.as_ref() == Some(&asked) {
                        break snapshot.files;
                    }
                }
            })
            .await
            .expect("the read answers the request")
        }
    };
    let held = answer(request(SEEDED_RELEASE_ID)).await;
    assert_eq!(held.map(|files| files.len()), Some(0), "the release holds no files");
    assert!(answer(request("no-such-release")).await.is_none());
}
