//! Candidate folders as a finished scan stores them, for the tests of the
//! crates above this one.

use crate::ImportTables;
use bae_import_base::folder_scanner::{
    CandidateFile, CategorizedFiles, FileRole, FolderCandidate, ReleaseFileScope, ScanItem,
    ScannedFile,
};
use bae_store::Store;

/// The candidate folders `names` below `root`, each of one FLAC of a size of
/// its own, as one finished scan of `root` stores them.
pub async fn scanned_candidates(
    db: &Store,
    root: &std::path::Path,
    names: &[&str],
) -> Vec<FolderCandidate> {
    let tables = ImportTables::new(db.clone());
    tables.add_watched_import_folder(root).await.expect("the folder is watched");
    let generation = tables
        .begin_folder_scan(root, bae_import_base::VolumeKind::Local)
        .await
        .expect("the scan begins");
    let mut candidates = Vec::new();
    for (size, name) in (1_000..).zip(names) {
        let folder = root.join(name);
        let file = ScannedFile::new(folder.join("01.flac"), "01.flac".to_string(), size, 1)
            .with_test_flac_audio();
        let candidate = FolderCandidate {
            path: folder.clone(),
            file_root: folder,
            name: name.to_string(),
            files: CategorizedFiles {
                files: vec![CandidateFile { file, role: FileRole::Audio }],
                parts: Vec::new(),
            },
            watched_folder_path: root.to_path_buf(),
            scope: ReleaseFileScope::Recursive,
            file_edit_revision: 0,
            relative_folder: bae_import_base::RelativeFolder::test(name),
            grouping: None,
        };
        tables
            .save_folder_scan_item(root, generation, &ScanItem::Valid(candidate.clone()))
            .await
            .expect("the scan's write runs");
        candidates.push(candidate);
    }
    tables.finish_folder_scan(root, generation, None).await.expect("the scan finishes");
    candidates
}
