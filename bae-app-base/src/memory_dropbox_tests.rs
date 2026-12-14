use super::*;
use crate::test_libraries::{
    installation_in, on_app_runtime, test_library_from_handle, TestLibrary, TestSources,
};
use bae_members::membership::DeviceCutOff;
use bae_util::test_files::TestFolder;

/// A token server as Dropbox's answers a sign-in's code.
async fn token_server() -> (String, tokio::task::JoinHandle<()>) {
    let router = axum::Router::new().fallback(|| async {
        axum::Json(serde_json::json!({
            "access_token": "access",
            "refresh_token": "refresh",
            "token_type": "Bearer",
            "expires_in": 3600,
        }))
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint = format!("http://{}", listener.local_addr().unwrap());
    let server =
        bae_util::test_spawn::task(async move { axum::serve(listener, router).await.unwrap() });
    (endpoint, server)
}

/// The library `handle` holds, opened in `folder` as the app opens one, with
/// sync running.
async fn synced_library(
    handle: coven::CovenHandle,
    folder: &TestFolder,
    sources: &TestSources,
) -> TestLibrary {
    let library = test_library_from_handle(
        handle,
        folder.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
        sources,
    )
    .await;
    library.manager().attach_and_start_sync().await.unwrap();
    library
}

/// Failed passes enough that the wait after the last is over four minutes.
const OFFLINE_PASSES: u32 = 9;

async fn sync_pass(library: &TestLibrary) {
    library.manager().retry_now().await.unwrap().await;
}

/// The owner removes a tablet of their own while the laptop's sync waits out
/// the failures of a time it was offline: they are offered the cut-off, and
/// confirming it changes nothing until the removal has synced.
#[test]
fn a_removal_that_has_not_synced_cannot_be_confirmed_cut_off() {
    on_app_runtime(async {
        let (endpoint, server) = token_server().await;
        let sources = TestSources::system();
        let locations = coven::MemoryLocations::new(sources.clock().clone());
        let diagnostics = bae_diagnostics::Diagnostics::noop();
        let (laptop_folder, tablet_folder) = (TestFolder::new(), TestFolder::new());
        let devices =
            [(); 2].map(|()| MemoryDropboxDevice::new(&locations, endpoint.clone(), None).unwrap());
        let [laptop_dropbox, tablet_dropbox] = &devices;
        let builder = |device: &MemoryDropboxDevice, folder: &TestFolder| {
            device.configure(sources.builder(&installation_in(folder)))
        };

        let laptop = crate::create_library(
            builder(laptop_dropbox, &laptop_folder),
            bae_store::EnteredName::parse("Household").unwrap(),
            bae_store::EnteredName::parse("Robin").unwrap(),
            "Laptop",
            &diagnostics,
        )
        .await
        .unwrap();
        let folder = laptop_dropbox.folder();
        laptop.authenticate(folder.oauth_access().unwrap()).await.unwrap();
        let setup = Box::pin(laptop.setup_oauth_storage(folder, &|_| ())).await.unwrap();
        let laptop = synced_library(laptop, &laptop_folder, &sources).await;

        let (_cancel, cancelled) = tokio::sync::watch::channel(false);
        let tablet = crate::restore_from_code(
            builder(tablet_dropbox, &tablet_folder),
            setup.restore_code.as_str(),
            None,
            "Tablet",
            |_| {},
            &cancelled,
            &diagnostics,
        )
        .await
        .unwrap();
        let tablet_id = tablet.device_id();
        let tablet = synced_library(tablet, &tablet_folder, &sources).await;
        sync_pass(&tablet).await;
        sync_pass(&laptop).await;
        tablet.manager().close().await.unwrap();

        // Each failed pass doubles the wait before the next, so sync makes
        // none of its own for minutes.
        laptop_dropbox.set_online(false);
        for _ in 0..OFFLINE_PASSES {
            sync_pass(&laptop).await;
        }
        laptop_dropbox.set_online(true);
        let removal = laptop.membership().remove_device_offering_cut_off(tablet_id).await.unwrap();
        assert!(removal.offers_cut_off, "{removal:?}");
        assert_eq!(
            laptop.membership().confirm_device_cut_off(tablet_id).await.unwrap(),
            DeviceCutOff::DeviceNotGone
        );

        let outcome = laptop.manager().retry_now().await.unwrap().await;
        assert!(matches!(outcome, bae_sync_status::SyncRetryOutcome::Synced), "{outcome:?}");
        assert_eq!(
            laptop.membership().confirm_device_cut_off(tablet_id).await.unwrap(),
            DeviceCutOff::Confirmed
        );

        laptop.manager().close().await.unwrap();
        server.abort();
    });
}
