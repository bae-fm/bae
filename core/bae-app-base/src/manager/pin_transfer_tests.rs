use super::*;
use bae_diagnostics::{
    AppDiagnosticMetadata, DatadogDiagnosticsConfig, DiagnosticEvent, Diagnostics,
    RecordingTransport,
};
use bae_util::test_files::TestFolder;
use coven::Storage;
use std::sync::Arc;

/// A `LibraryManager` (over an empty test DB) whose diagnostics ship to a
/// recording transport, so an emitted event can be read back off the wire, and
/// the memory storage its store can be set up on.
async fn manager_with_recording_transport() -> (
    LibraryManager,
    Diagnostics,
    Arc<RecordingTransport>,
    TestFolder,
    Arc<coven::MemoryStorage>,
    bae_store::Store,
) {
    let home = TestFolder::new();
    let storage = Arc::new(
        coven::MemoryStorage::builder()
            .clock(Arc::new(coven::SystemClock))
            .build()
            .expect("memory storage builds"),
    );
    let sources = crate::test_libraries::TestSources::system();
    let (_installation, handle) = bae_store::test_fixtures::kept_store::blank_store_in(
        crate::SCHEMA,
        &bae_app_dir::AppDir::under_home(home.path()).unwrap().coven_app_dir(),
        &sources,
        |builder| builder.storage_connector(storage.clone()),
    )
    .await;
    let database = sources.store(handle);
    let store = database.clone();

    let transport = Arc::new(RecordingTransport::new(vec![]));
    let config = DatadogDiagnosticsConfig {
        datadog_site: "datadoghq.com".to_string(),
        client_token: "client-token".to_string(),
        source: "test".to_string(),
        app: AppDiagnosticMetadata {
            service: "bae".to_string(),
            environment: "test".to_string(),
            app_version: "1.2.3".to_string(),
            edition: "bae".to_string(),
            git_commit: "abc123".to_string(),
        },
    };
    let diagnostics = Diagnostics::recording_to(
        config,
        Arc::new(coven::SystemClock),
        Arc::new(coven::SequentialIds::new()),
        transport.clone(),
    )
    .expect("diagnostics starts");

    let library = crate::test_libraries::TestLibrary::open_with(
        database,
        bae_app_dir::AppDir::under_home(home.path()).unwrap(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
        diagnostics.clone(),
    )
    .await;
    let manager = LibraryManager::clone(library.manager());
    (manager, diagnostics, transport, home, storage, store)
}

fn shipped_events(
    diagnostics: &Diagnostics,
    transport: &RecordingTransport,
) -> Vec<DiagnosticEvent> {
    diagnostics.flush_blocking(bae_util::test_channels::HANG_GUARD).expect("flush succeeds");
    transport
        .requests()
        .iter()
        .flat_map(|request| serde_json::from_slice::<Vec<DiagnosticEvent>>(&request.body).unwrap())
        .collect()
}

/// Each pin that ends ships an event to the wire: one that failed
/// `storage_transfer_failed`, and one that finished `storage_transfer_completed`
/// with its count of files.
#[tokio::test]
async fn a_pin_ships_how_it_ended() {
    let (manager, diagnostics, transport, _home, storage, store) =
        manager_with_recording_transport().await;
    store
        .setup_s3_storage(
            storage.config(),
            "test-key".into(),
            coven::SecretText::new("test-secret".into()),
            &|_| (),
        )
        .await
        .unwrap();
    let folder = TestFolder::new();
    let release = crate::test_libraries::insert_local_release_with_files(
        &manager.records,
        &folder,
        "pinned",
        "Album Title",
        &[("track.flac", b"track-bytes")],
    )
    .await;

    // No file of it is in the cloud yet, so its pin fails.
    crate::test_libraries::pin_and_wait(&manager.transfers, &release.id).await.unwrap_err();

    manager.transfers.upload_release(&release.id).await.unwrap();
    tests::wait_for_landed_upload(&manager, &release.id).await;
    crate::test_libraries::pin_and_wait(&manager.transfers, &release.id).await.unwrap();
    // coven tells the end of a pin after the write that ends it, so bae may
    // record the event after the pin is gone from the queue.
    let of_the_pin = async |name: &str| {
        let ended = |event: &DiagnosticEvent| event.name == name && event.fields["action"] == "pin";
        tokio::time::timeout(bae_util::test_channels::HANG_GUARD, transport.until_handed(ended))
            .await
            .unwrap_or_else(|_| panic!("a pin that ended records {name}"));
        shipped_events(&diagnostics, &transport).into_iter().find(ended).expect("the event ships")
    };
    let failed = of_the_pin("storage_transfer_failed").await;
    assert_eq!(failed.fields["release_id"], serde_json::json!(release.id));
    let finished = of_the_pin("storage_transfer_completed").await;
    assert_eq!(finished.fields["release_id"], serde_json::json!(release.id));
    assert_eq!(finished.fields["file_count"], serde_json::json!(1));
}

#[tokio::test]
async fn a_failed_upload_batch_ships_storage_transfer_failed() {
    let (manager, diagnostics, transport, _home, storage, store) =
        manager_with_recording_transport().await;
    store
        .setup_s3_storage(
            storage.config(),
            "test-key".into(),
            coven::SecretText::new("test-secret".into()),
            &|_| (),
        )
        .await
        .unwrap();

    let folder = TestFolder::new();
    let empty = crate::test_libraries::insert_local_release_with_files(
        &manager.records,
        &folder,
        "empty",
        "Empty Album",
        &[],
    )
    .await;

    let outcome = manager
        .transfers
        .upload_releases(std::slice::from_ref(&empty.id))
        .await
        .expect("a per-release refusal is returned as a batch outcome");
    assert!(outcome.release_ids.is_empty(), "{outcome:?}");
    let [refusal] = outcome.refusals.as_slice() else {
        panic!("one release is refused: {outcome:?}");
    };
    assert_eq!(refusal.release_id, empty.id);

    let events = shipped_events(&diagnostics, &transport);
    let failed = events
        .iter()
        .find(|event| event.name == "storage_transfer_failed")
        .expect("a failed batch ships storage_transfer_failed");
    assert_eq!(failed.fields["action"], serde_json::json!("upload"));
    assert_eq!(failed.fields["release_id"], serde_json::json!(empty.id));
}
