//! The library manager's parts, each built once from the library's opened
//! store. The app's bootstrap and every test that opens a library call this,
//! so tests open a library through the app's wiring. The caller opens the
//! store and builds what the manager shares with the library's services:
//! the import's release reads and tables and the closing token. The caller
//! passes them by name.

use crate::{CancellationToken, LibraryManager};
use bae_diagnostics::Diagnostics;
use bae_store::{DbError, Store};
use bae_sync_status::SyncStatus;
use coven::{ClockRef, IdSourceRef};

/// Open the library manager over the library's store, with the services it
/// drives built from that store. `closing` ends its tasks when it closes.
pub async fn open_library_manager(
    store: Store,
    preferences: bae_preferences::PreferencesRow,
    records: bae_records::Records,
    profiles: bae_members::Profiles,
    membership: bae_members::Membership,
    sync_status: SyncStatus,
    #[cfg(desktop)] release_reads: bae_import::ReleaseReads,
    #[cfg(desktop)] import_tables: bae_import::tables::ImportTables,
    closing: CancellationToken,
    app_dir: bae_app_dir::AppDir,
    clock: ClockRef,
    ids: IdSourceRef,
    files: coven::FileBudget,
    diagnostics: Diagnostics,
    runtime_handle: tokio::runtime::Handle,
    tiles: bae_pictures::tile_cache::PictureTiles,
    remote_images: bae_catalogs::remote_image::RemoteImageCache,
    #[cfg(desktop)] catalogs: bae_import::CatalogSessions,
) -> Result<LibraryManager, DbError> {
    let downloads = bae_transfers::Downloads::new(store.clone());
    #[cfg(desktop)]
    let outputs = bae_transfers::Outputs::new(store.clone());
    LibraryManager::open(
        store,
        preferences,
        records,
        profiles,
        membership,
        sync_status,
        app_dir,
        clock,
        ids,
        files,
        diagnostics,
        runtime_handle,
        tiles,
        remote_images,
        #[cfg(desktop)]
        catalogs,
        #[cfg(desktop)]
        release_reads,
        #[cfg(desktop)]
        import_tables,
        downloads,
        #[cfg(desktop)]
        outputs,
        closing,
    )
    .await
}
