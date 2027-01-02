use super::*;
use std::sync::Arc;

async fn start(host: &Arc<crate::BridgeHost>) -> crate::BridgeStartup {
    let loading = crate::BridgeLibraryLoading::new(host.clone());
    let cancellation = bae_bridge_shared::BridgeCancellation::new();
    host.clone().start_app(false, loading, cancellation).await.unwrap()
}

/// A removal that stops after leaving the store is reported, read back by
/// the host after the library is gone, and finished there.
#[cfg(unix)]
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn an_unfinished_removal_is_reported_and_finished_by_the_host() {
    use std::os::unix::fs::PermissionsExt;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_stack_size(16 * 1024 * 1024)
        .enable_all()
        .build()
        .unwrap();
    let (library, root) = bae_app_base::test_libraries::setup_fresh_library(&runtime);
    root.create_folder(library.manager().library_path().join("cache"));
    let services = runtime.block_on(async move {
        bae_app_base::test_libraries::start_services(&library)
            .await
            .expect("the test library's services start")
    });
    let host = crate::handle::tests::test_host(root.path());
    let app = Arc::new(
        crate::host::start_handle(host.clone(), bae_diagnostics::Diagnostics::noop())(
            crate::handle::root::over(
                services,
                &bae_app_dir::AppDir::under_home(root.path()).unwrap(),
                &runtime,
            ),
            runtime,
        )
        .unwrap(),
    );
    let libraries = bae_app_dir::AppDir::under_home(root.path()).unwrap().libraries();
    root.set_permissions(&libraries, std::fs::Permissions::from_mode(0o555));
    let caller = tokio::runtime::Runtime::new().unwrap();
    let result = caller.block_on(app.clone().remove_library(None)).unwrap();
    let BridgeLibraryRemoval::Unfinished { removal } = result else {
        panic!("the directory left behind must be reported");
    };
    assert!(removal.error.to_string().contains("store was removed"), "{}", removal.error);
    assert!(removal.can_retry, "a directory that can't be deleted can be deleted later");
    drop(app);

    caller.block_on(async {
        let started = start(&host).await;
        let crate::BridgeStartupAnswer::RemovalUnfinished { removal } = started.answer else {
            panic!("a removal with files left comes before any library");
        };
        assert!(removal.can_retry);
        let finished =
            host.clone().finish_removals(crate::BridgeLibrarySetup::new(host.clone())).await;
        let BridgeLibraryRemoval::Unfinished { removal } = finished else {
            panic!("the directory is still left behind");
        };
        assert!(removal.files_remain && removal.can_retry);
        root.set_permissions(&libraries, std::fs::Permissions::from_mode(0o755));
        let setup = crate::BridgeLibrarySetup::new(host.clone());
        let finished = host.clone().finish_removals(setup.clone()).await;
        assert!(matches!(finished, BridgeLibraryRemoval::Removed));
        let finishing = |done, total| {
            Some(crate::types::BridgeFastValue::SetupProgress {
                progress: bae_bridge_shared::BridgeSetupProgress::new(
                    bae_bridge_shared::BridgeSetupStep::FinishingRemovals,
                    done,
                    total,
                ),
            })
        };
        assert_eq!(
            setup.written(),
            vec![finishing(0, 0), finishing(0, 1), finishing(1, 1), None],
            "finishing counts the removal it finishes"
        );
        let started = start(&host).await;
        assert!(matches!(started.answer, crate::BridgeStartupAnswer::NoLibrary));
        let nothing_left =
            host.clone().finish_removals(crate::BridgeLibrarySetup::new(host.clone())).await;
        assert!(matches!(nothing_left, BridgeLibraryRemoval::Removed));
    });
}

/// A keychain that refuses to delete the saved restore code of a library that
/// this computer kept leaves a removal that Retry finishes.
#[test]
fn a_removal_the_keychain_stopped_can_be_retried() {
    let refused = || {
        let refused = coven::KeyError::Unavailable("refused".into());
        let codes = Box::new(coven::BootstrapError::SecureStorage(refused));
        bae_app_base::LibraryError::SavedRestoreCode(codes.into())
    };
    let stopped = bae_app_base::LibraryRemovalError::Unfinished(refused());
    let Ok(BridgeLibraryRemoval::Unfinished { removal }) =
        BridgeLibraryRemoval::from_core(Err(stopped))
    else {
        panic!("the store is gone, and the code is left");
    };
    assert!(removal.files_remain && removal.can_retry);

    let finishing = BridgeLibraryRemoval::from_finishing(Err(refused().into()));
    let BridgeLibraryRemoval::Unfinished { removal } = finishing else {
        panic!("the code is still left");
    };
    assert!(removal.can_retry);
}

/// Retry is offered while files remain and core says trying again can get past
/// why they do.
#[test]
fn a_removal_can_be_retried_only_while_files_remain_for_a_passing_reason() {
    let busy = || BridgeError::diagnostic(bae_bridge_shared::BridgeErrorCategory::Network, "busy");
    let damaged =
        BridgeError::diagnostic(bae_bridge_shared::BridgeErrorCategory::Database, "damaged");
    assert!(BridgeUnfinishedRemoval::new(busy(), true).can_retry);
    assert!(!BridgeUnfinishedRemoval::new(busy(), false).can_retry);
    assert!(!BridgeUnfinishedRemoval::new(damaged, true).can_retry);
}
