//! The import list's counts and queue summary as the apps read them.

use super::{subscribe_import_counts, subscribe_queue_summary};
use crate::types::{BridgeImportCounts, BridgeImportQueueSummary};
use bae_import::tables::ImportTables;

/// The import tables of an empty library, with the folder that holds it.
async fn library() -> (bae_store::Store, ImportTables, std::path::PathBuf, impl Sized) {
    let (store, temp, _bugs) =
        bae_store::test_fixtures::temp_db_hearing_bugs(bae_app_base::SCHEMA).await;
    let tables = ImportTables::new(store.clone());
    let root = temp.path().join("music");
    (store, tables, root, temp)
}

/// With nothing in flight, every count is zero.
#[tokio::test]
async fn an_idle_library_counts_nothing_in_flight() {
    let (store, _tables, _root, _temp) = library().await;
    let counts = subscribe_import_counts(&store).next_inline().await.unwrap().unwrap();
    assert_eq!(
        counts,
        BridgeImportCounts {
            identified: 0,
            admitted: 0,
            identified_fraction: 0.0,
            imports_in_flight: 0,
        }
    );
}

/// The summary says whether bae watches a folder, and a new watched folder
/// reaches the open read.
#[tokio::test]
async fn watching_a_folder_reaches_the_summary() {
    let (store, tables, root, _temp) = library().await;
    let mut live = subscribe_queue_summary(&store);
    assert_eq!(
        live.next_inline().await.unwrap().unwrap(),
        BridgeImportQueueSummary { has_watched_folders: false, has_groups: false }
    );

    tables.add_watched_import_folder(&root).await.unwrap();

    assert_eq!(
        live.next_inline().await.unwrap().unwrap(),
        BridgeImportQueueSummary { has_watched_folders: true, has_groups: false }
    );
}
