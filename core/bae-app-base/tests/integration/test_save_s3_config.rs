//! `save_s3_config` asks Coven to prepare the provider and persists the returned
//! config only after Coven installs the connection. A failed probe therefore
//! leaves bae's config unchanged; Coven's own setup tests cover custody rollback.
//!
//! Hermetic: pointing the probe at an address nothing listens on
//! (`127.0.0.1:1`) fails the probe with connection-refused — no server, no
//! `#[ignore]`, no env. The live-bucket probe outcomes (missing bucket, bad
//! secret) are coven's own `S3CloudHome::probe` tests; bae's contribution is the
//! atomicity asserted here.

use bae_app_base::test_libraries::setup_fresh_library;
use bae_diagnostics::UiErrorCategory;
use bae_sync_status::S3ConfigData;

use crate::own_process::in_own_process;

fn unreachable_s3_config() -> S3ConfigData {
    S3ConfigData {
        bucket: "any-bucket".to_string(),
        region: "us-east-1".to_string(),
        endpoint: Some("http://127.0.0.1:1".to_string()),
        access_key: "any-key".to_string(),
        secret_key: "any-secret".to_string(),
        profile: None,
    }
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn probe_failure_persists_nothing_and_surfaces_as_storage_setup_network() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let (library, _tmp) = setup_fresh_library(&runtime);

    // Nothing listens on port 1, so the probe fails with connection-refused
    // before `save_s3_config` reaches any of its persisting steps.
    let err = runtime
        .block_on(library.sync_status().save_s3_config(unreachable_s3_config(), &|_| ()))
        .map_err(bae_app_base::LibraryError::from)
        .expect_err("an unreachable endpoint must fail the probe");
    // An unreachable backend is the network case within the cloud-setup
    // category, distinct from the authentication and permission cases.
    assert_eq!(
        err.category(),
        UiErrorCategory::Storage(coven::StorageFailure::Network),
        "got: {err}"
    );

    // The library is untouched: no provider recorded and sync is unconfigured.
    assert!(!runtime.block_on(library.manager().is_sync_configured()).unwrap());
}

/// Runs in its own process: a host stack too narrow for the save overflows,
/// and an overflow aborts the process it happens in.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn save_s3_config_survives_a_narrow_host_stack() {
    in_own_process("test_save_s3_config::save_s3_config_survives_a_narrow_host_stack", || {
        let runtime = tokio::runtime::Runtime::new().expect("build test runtime");
        let (library, _dir) = setup_fresh_library(&runtime);
        std::thread::scope(|scope| {
            std::thread::Builder::new()
                .name("narrow-s3-host".to_string())
                .stack_size(512 * 1024)
                .spawn_scoped(scope, move || {
                    runtime
                        .block_on(
                            library.sync_status().save_s3_config(unreachable_s3_config(), &|_| ()),
                        )
                        .expect_err("an unreachable endpoint must fail the probe");
                })
                .expect("spawn narrow S3 host")
                .join()
                .expect("narrow S3 host completes");
        });
    });
}
