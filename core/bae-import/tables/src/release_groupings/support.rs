//! Helpers the tests of this module, and the tests of the crates above it, share.

use super::*;
use crate::tests::candidate;
use bae_import_base::folder_scanner::{FolderCandidate, ScanItem};
use bae_import_base::watched_path::host_root;
use bae_store::test_fixtures::empty_db;

/// `names` under one watched root, scanned to completion.
pub async fn scanned(
    names: &[&str],
) -> (Store, bae_util::test_files::TestFolder, Vec<FolderCandidate>) {
    scanned_over(crate::TEST_SCHEMA, names).await
}

/// [`scanned`] over a library opened on `schema`, for the tests of a crate
/// that adds tables above these.
pub async fn scanned_over(
    schema: &'static bae_store::Schema,
    names: &[&str],
) -> (Store, bae_util::test_files::TestFolder, Vec<FolderCandidate>) {
    let root = host_root("/music");
    scanned_folders_over(schema, names.iter().map(|name| candidate(&root, name)).collect()).await
}

/// `folders`, under the watched root `/music`, scanned to completion.
pub async fn scanned_folders(
    folders: Vec<FolderCandidate>,
) -> (Store, bae_util::test_files::TestFolder, Vec<FolderCandidate>) {
    scanned_folders_over(crate::TEST_SCHEMA, folders).await
}

/// [`scanned_folders`] over a library opened on `schema`.
pub async fn scanned_folders_over(
    schema: &'static bae_store::Schema,
    folders: Vec<FolderCandidate>,
) -> (Store, bae_util::test_files::TestFolder, Vec<FolderCandidate>) {
    let (db, temp) = empty_db(schema).await;
    let tables = crate::ImportTables::new(db.clone());
    let root = host_root("/music");
    tables.add_watched_import_folder(&root).await.unwrap();
    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    let mut candidates = Vec::new();
    for mut folder in folders {
        // A file of its own per folder, so no two share a path on disk.
        for entry in &mut folder.files.files {
            entry.file.version.path = folder.path.join(&entry.file.relative_path);
        }
        tables
            .save_folder_scan_item(&root, generation, &ScanItem::Valid(folder.clone()))
            .await
            .unwrap()
            .expect("the scan generation is current");
        candidates.push(folder);
    }
    tables.finish_folder_scan(&root, generation, None).await.unwrap();
    (db, temp, candidates)
}

pub async fn stored(db: &Store, key: &bae_import_base::CandidateKey) -> Option<ScanItem> {
    let tables = crate::ImportTables::new(db.clone());
    tables.load_folder_scan_item(key).await.unwrap()
}
