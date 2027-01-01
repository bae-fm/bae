//! The calls that set up the library's storage.

use bae_bridge_shared::OperationRuntime;

use crate::{BridgeSaveSyncConfig, BridgeSync};

/// Setting S3 up as the library's storage writes the steps coven reports into
/// the setup's stream, the last its creating the library in storage, and the
/// stream holds nothing once the setup ends.
#[test]
fn setting_up_s3_storage_writes_its_steps() {
    let root = bae_util::test_files::TestFolder::new();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_stack_size(16 * 1024 * 1024)
        .enable_all()
        .build()
        .unwrap();
    let (library, storage) = runtime.block_on(bae_app_base::test_libraries::storage_library(
        root.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    ));
    let coven::StorageConfig::S3 { bucket, region, endpoint, profile } =
        coven::Storage::config(storage.as_ref())
    else {
        panic!("the memory provider uses S3 configuration");
    };
    let services = runtime.block_on(async move {
        bae_app_base::test_libraries::start_services(&library)
            .await
            .expect("the test library's services start")
    });
    let operations =
        OperationRuntime::new(runtime.handle().clone(), bae_diagnostics::Diagnostics::noop())
            .with_changes(services.manager().undelivered_changes());
    #[cfg(desktop)]
    let keeping = runtime.block_on(bae_own_computer::test_fixtures::keeping_on_loopback(
        services.store().clone(),
        services.sync_status().clone(),
        root.path().join("serving.json"),
        bae_own_computer::LocalNetwork::empty(bae_diagnostics::Diagnostics::noop()),
        &bae_own_computer::test_fixtures::TestMachine::new(false),
    ));
    let sync = BridgeSync::new(
        services.clone(),
        #[cfg(desktop)]
        keeping.clone(),
        operations,
    );
    let run = sync.new_storage_setup_run();

    runtime
        .block_on(sync.clone().save_sync_config(
            BridgeSaveSyncConfig {
                bucket,
                region,
                endpoint: endpoint.map(|url| url.to_string()),
                access_key: "test-access".into(),
                secret_key: "test-secret".into(),
                profile: profile.map(bae_bridge_shared::BridgeS3Profile::from_core),
            },
            Some(run.clone()),
        ))
        .unwrap();

    let written = run.written();
    assert_eq!(written.last(), Some(&None), "{written:?}");
    assert_eq!(
        written.iter().rev().nth(1),
        Some(&Some(bae_bridge_shared::BridgeStorageSetupProgress::from_core(coven::Progress {
            step: coven::StorageSetupStep::CreatingStore,
            done: 1,
            total: 1,
        }))),
        "{written:?}"
    );
    #[cfg(desktop)]
    runtime.block_on(keeping.shutdown());
    runtime.block_on(services.close()).unwrap();
}
