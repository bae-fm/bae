//! Libraries whose storage calls reach an isolated in-memory provider.

use crate::followed::value_matching;
use std::sync::Arc;

use crate::LibraryManager;
use bae_catalogs::providers::Providers;
use coven::{MemoryStorage, Storage};

/// Creates a store like [`storage_library`] that opens the person's files
/// within `files`, a budget the test sizes and watches.
pub async fn storage_library_within(
    directory: &std::path::Path,
    providers: Providers,
    http: bae_util::http::Http,
    files: coven::FileBudget,
) -> (super::TestLibrary, Arc<MemoryStorage>) {
    let sources =
        super::TestSources::on_budget(&(Arc::new(coven::SystemClock) as coven::ClockRef), files);
    let (library, storage, _installation) =
        storage_library_on(directory, providers, http, sources).await;
    (library, storage)
}

/// Create a store in its own installation, with an injected provider, before
/// setup.
pub async fn storage_library(
    directory: &std::path::Path,
    providers: Providers,
    http: bae_util::http::Http,
) -> (super::TestLibrary, Arc<MemoryStorage>) {
    let (library, storage, _installation) =
        storage_library_with_installation(directory, providers, http).await;
    (library, storage)
}

/// [`storage_library`] with the installation that runs it, through which a
/// test changes the device's network.
pub async fn storage_library_with_installation(
    directory: &std::path::Path,
    providers: Providers,
    http: bae_util::http::Http,
) -> (super::TestLibrary, Arc<MemoryStorage>, coven::Coven) {
    storage_library_on(directory, providers, http, super::TestSources::system()).await
}

/// Creates a store like [`storage_library`] on `sources`.
async fn storage_library_on(
    directory: &std::path::Path,
    providers: Providers,
    http: bae_util::http::Http,
    sources: super::TestSources,
) -> (super::TestLibrary, Arc<MemoryStorage>, coven::Coven) {
    let storage = MemoryStorage::builder().clock(sources.clock().clone()).build().unwrap();
    storage_library_over(directory, providers, http, sources, Arc::new(storage)).await
}

/// Creates a store like [`storage_library`] on `sources`, over `storage`.
async fn storage_library_over(
    directory: &std::path::Path,
    providers: Providers,
    http: bae_util::http::Http,
    sources: super::TestSources,
    storage: Arc<MemoryStorage>,
) -> (super::TestLibrary, Arc<MemoryStorage>, coven::Coven) {
    let app_dir = bae_app_dir::AppDir::under_home(directory).unwrap();
    let (installation, handle) = bae_store::test_fixtures::kept_store::blank_store_in(
        crate::SCHEMA,
        &app_dir.coven_app_dir(),
        &sources,
        |builder| builder.storage_connector(storage.clone()),
    )
    .await;
    let library =
        super::test_library_from_handle(handle, directory, providers, http, &sources).await;
    library.manager().start().unwrap();
    (library, storage, installation)
}

/// A library and the storage it syncs with, as a test process made them once
/// and closed them: each test that starts from them opens a copy of its own.
pub struct StorageLibraryCopy {
    installation: coven::InstallationCopy,
    locations: coven::MemoryLocationsCopy,
    /// Where the storage is, so a copy of it is found at the same place.
    config: coven::StorageConfig,
    store: coven::StoreId,
}

impl StorageLibraryCopy {
    /// Make a library like [`storage_library`], connect its storage, run
    /// `fill` on it, and close and copy them, with what `fill` returned.
    pub async fn make<T>(
        providers: Providers,
        http: bae_util::http::Http,
        fill: impl AsyncFnOnce(&super::TestLibrary) -> T,
    ) -> (Self, T) {
        let directory = bae_util::test_files::TestFolder::new();
        let sources = super::TestSources::system();
        let locations = coven::MemoryLocations::new(sources.clock().clone());
        let config = MemoryStorage::builder().build().unwrap().config();
        let storage = Arc::new(locations.storage(&config).unwrap());
        let (library, storage, installation) =
            storage_library_over(directory.path(), providers, http, sources, storage).await;
        connect_storage(library.manager(), library.store(), &storage).await;
        let filled = fill(&library).await;
        library.manager().close().await.expect("close the library to copy");
        let made = Self {
            store: library.store().store_id(),
            installation: installation.copy().await.unwrap(),
            locations: locations.copy().await,
            config,
        };
        (made, filled)
    }

    /// Open a copy in `directory`, with its storage and the installation that
    /// runs it, once its first pass has ended synced.
    pub async fn open(
        &self,
        directory: &std::path::Path,
        providers: Providers,
        http: bae_util::http::Http,
    ) -> (super::TestLibrary, Arc<MemoryStorage>, coven::Coven) {
        let app_dir = bae_app_dir::AppDir::under_home(directory).unwrap();
        let sources = super::TestSources::system();
        let installation = sources.installation(app_dir.coven_app_dir());
        installation.add_copy(&self.installation).unwrap();
        let locations = coven::MemoryLocations::new(sources.clock().clone());
        locations.add_copy(&self.locations).unwrap();
        let storage = Arc::new(locations.storage(&self.config).unwrap());
        let handle = bae_store::test_devices::reopen_store(
            crate::SCHEMA,
            &installation,
            &sources,
            storage.clone(),
            self.store,
        )
        .await;
        let library =
            super::test_library_from_handle(handle, directory, providers, http, &sources).await;
        library.manager().start().unwrap();
        library.store().start_sync().await.unwrap();
        ends_synced(library.manager()).await;
        (library, storage, installation)
    }
}

/// Wait until the library's last pass ended synced.
async fn ends_synced(manager: &LibraryManager) {
    let mut status = manager.subscribe_sync_status();
    value_matching(&mut status, |value| value.coven.state == coven::SyncState::Synced).await;
}

/// Set up storage and wait for its first pass to end synced, then pause
/// uploads while the caller seeds its queue. Sync stays started: coven
/// uploads only while it is.
pub async fn connect_storage(
    manager: &LibraryManager,
    store: &bae_store::Store,
    storage: &MemoryStorage,
) {
    let coven::StorageConfig::S3 { bucket, region, endpoint, profile } = storage.config() else {
        panic!("the memory provider uses S3 configuration");
    };
    bae_sync_status::SyncStatus::new(store.clone())
        .save_s3_config(
            bae_sync_status::S3ConfigData {
                bucket,
                region,
                endpoint: endpoint.map(|url| url.to_string()),
                profile,
                access_key: "test-access".into(),
                secret_key: "test-secret".into(),
            },
            &|_| (),
        )
        .await
        .unwrap();
    ends_synced(manager).await;
    store.set_uploads_paused(true).await.unwrap();
}

/// Remove the provider object read for this file, then discard the cached copy.
pub async fn remove_uploaded_file(
    manager: &LibraryManager,
    storage: &MemoryStorage,
    file_id: &str,
) {
    let reference = manager.release_file_ref_for_test(file_id).await.unwrap();
    manager.evict_file_for_test(reference.id()).await.unwrap();
    let before = storage.reads().await.len();
    manager.materialize_release_file_for_test(file_id).await.unwrap();
    let reads = storage.reads().await;
    let objects: std::collections::BTreeSet<_> =
        reads[before..].iter().map(|(path, _, _)| path.clone()).collect();
    assert_eq!(objects.len(), 1, "the file read names exactly one provider object");
    for object in objects {
        storage.delete(&object).await.unwrap();
    }
    manager.evict_file_for_test(reference.id()).await.unwrap();
}

/// Wait until the library's downloads are what `done` looks for, and return
/// them.
pub async fn downloads_until(
    transfers: &bae_transfers::Transfers,
    done: impl Fn(&[bae_transfers::download_rows::ListedDownload]) -> bool,
) -> Vec<bae_transfers::download_rows::ListedDownload> {
    let mut values = transfers.subscribe_downloads();
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        loop {
            let downloads = values.next_inline().await.expect("the query stays open").unwrap();
            if done(&downloads) {
                return downloads;
            }
        }
    })
    .await
    .expect("the downloads reach the state waited for")
}

/// Wait until each download of `release_ids` ended: `Ok` when each finished,
/// else the error that the first one that failed shows.
pub async fn downloads_ended(
    transfers: &bae_transfers::Transfers,
    release_ids: &[String],
) -> Result<(), Box<bae_diagnostics::UiError>> {
    let failed = |step: &bae_transfers::DownloadStep| {
        matches!(step, bae_transfers::DownloadStep::Failed { .. })
    };
    let left = downloads_until(transfers, |downloads| {
        downloads.iter().all(|row| !release_ids.contains(&row.release_id) || failed(&row.step))
    })
    .await;
    let error = left.into_iter().find_map(|row| match row.step {
        bae_transfers::DownloadStep::Failed { error } if release_ids.contains(&row.release_id) => {
            Some(Box::new(error))
        }
        _ => None,
    });
    error.map_or(Ok(()), Err)
}

/// Pin `release_id` and wait until coven has every file of it whole on this
/// device, or the pin failed.
pub async fn pin_and_wait(
    transfers: &bae_transfers::Transfers,
    release_id: &str,
) -> Result<(), Box<bae_diagnostics::UiError>> {
    let release_ids = [release_id.to_string()];
    transfers.enqueue_pins(release_ids.to_vec()).await.unwrap();
    downloads_ended(transfers, &release_ids).await
}

/// Move `release_ids` to this device, into `folder`, and wait until coven ran
/// the moves: `Ok` when each finished, else the first failure's text. A failed
/// move's copies are gone from the folder by then.
pub async fn move_to_this_device_and_wait(
    transfers: &bae_transfers::Transfers,
    release_ids: &[String],
    folder: &std::path::Path,
) -> Result<(), String> {
    // coven shows a failed move in its queue before it removes the copies, and
    // tells the move's end after.
    let mut ends = transfers.subscribe_download_ends().unwrap();
    let mut moving = transfers
        .move_releases_to_this_device(release_ids.to_vec(), folder)
        .await
        .map_err(|e| e.to_string())?;
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        while !moving.is_empty() {
            let ended = ends.next().await.expect("the store is open");
            if ended.kind == coven::DownloadKind::Move {
                moving.retain(|release_id| *release_id != ended.name);
            }
        }
    })
    .await
    .expect("each move ends");
    downloads_ended(transfers, release_ids).await.map_err(|error| {
        let bae_diagnostics::UiError::Diagnostic { detail, .. } = *error;
        detail
    })
}
