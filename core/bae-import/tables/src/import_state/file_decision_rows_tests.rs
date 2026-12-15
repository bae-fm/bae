//! A candidate's sheet decisions as stored and read back by the next scan.

use crate::import_state::tests::*;
use bae_store::test_fixtures::empty_db;
use bae_util::test_files::TestFolder;

/// The file decisions stored for `content_hash`.
async fn current_edits(
    tables: &crate::ImportTables,
    content_hash: &str,
) -> bae_import_base::folder_scanner::CandidateFileEdits {
    let hash = content_hash.to_string();
    let mut stored =
        tables.load_candidate_file_edits_of(std::slice::from_ref(&hash)).await.unwrap();
    stored.remove(&hash).unwrap_or_default()
}

/// A binding the user cleared survives a relaunch: it is stored under the
/// candidate's content hash, read back from a cold database, and the scan
/// that follows reports the folder as they settled it rather than as its
/// filenames read.
///
/// The scan is the point — a binding that round-tripped through SQLite but
/// never reached a folder's roles would be a stored value nothing consumes.
#[tokio::test]
async fn a_cleared_binding_survives_a_relaunch() {
    use bae_import_base::folder_scanner::{
        collect_release_candidate_files_with_scope, CandidateFileEdits, SheetBindingEdits,
        StoredCandidateEdits, UserSheetBinding,
    };

    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let tables = crate::ImportTables::new(db.clone());
    let folder = walkthrough_folder();
    let scanned = collect_release_candidate_files_with_scope(
        folder.path(),
        bae_import_base::ReleaseFileScope::Recursive,
        &StoredCandidateEdits::none(),
    )
    .unwrap();
    assert_eq!(scanned.track_count(), 12, "the unique same-stem audio is bound automatically");
    let root = folder.path().to_path_buf();
    tables.add_watched_import_folder(std::path::Path::new(&root)).await.unwrap();
    let generation = tables
        .begin_folder_scan(std::path::Path::new(&root), bae_import_base::VolumeKind::Local)
        .await
        .unwrap();
    let candidate = bae_import_base::folder_scanner::FolderCandidate {
        path: folder.path().to_path_buf(),
        file_root: folder.path().to_path_buf(),
        name: "Release".to_string(),
        files: scanned.clone(),
        watched_folder_path: std::path::PathBuf::from(&root),
        scope: bae_import_base::ReleaseFileScope::Recursive,
        file_edit_revision: 0,
        relative_folder: bae_import_base::RelativeFolder::root(),
        grouping: None,
    };
    tables
        .save_folder_scan_item(
            std::path::Path::new(&root),
            generation,
            &bae_import_base::folder_scanner::ScanItem::Valid(candidate),
        )
        .await
        .unwrap();
    tables.finish_folder_scan(std::path::Path::new(&root), generation, None).await.unwrap();

    let mut edits = SheetBindingEdits::default();
    edits.set_reference("cd.cue".to_string(), "cd.wav".to_string(), UserSheetBinding::Cleared);
    let candidate_edits = CandidateFileEdits { sheet_bindings: edits, ..Default::default() };
    let mut settled = scanned.clone();
    settled.apply_candidate_file_edits(&candidate_edits).unwrap();
    let hash = scanned.content_hash();
    let (metadata_revision, mut draft) = current_draft(&db, &hash).await;
    draft.tracks = bae_import_base::pane::blank_candidate_draft(&settled).tracks;
    crate::ImportTables::new(db.clone())
        .store_file_decisions(
            &as_read(&hash, metadata_revision),
            &bae_import_base::CandidateKey::folder(folder.path()),
            &candidate_edits,
            &[(bae_import_base::CandidateKey::folder(folder.path()), settled)],
            draft,
        )
        .await
        .unwrap();

    let current = current_edits(&tables, &scanned.content_hash()).await;
    assert_eq!(current.revision, 1);
    assert_eq!(
        current.sheet_bindings.get("cd.cue").and_then(|references| references.get("cd.wav")),
        Some(&UserSheetBinding::Cleared)
    );
    assert_eq!(current_edits(&tables, "missing").await, CandidateFileEdits::default());

    let restored = tables.load_folder_scan_snapshots().await.unwrap();
    let bae_import_base::folder_scanner::ScanItem::Valid(restored_candidate) =
        &restored[0].items[0]
    else {
        panic!("the persisted candidate keeps its valid variant");
    };
    assert_eq!(restored_candidate.file_edit_revision, 1);
    assert_eq!(restored_candidate.track_count(), 1);
    assert!(restored_candidate.files.bound_sheets().is_empty());

    // A subsequent scan reads the same decisions, at the revision they stand
    // at, and derives the same shape as the candidate restored before that
    // scan.
    let stored = crate::tests::known_of_root(&tables, folder.path()).await.0;
    assert_eq!(stored.revision_for_hash(&scanned.content_hash()), 1);
    assert_eq!(stored.revision_for_hash("missing"), 0);
    let reopened = collect_release_candidate_files_with_scope(
        folder.path(),
        bae_import_base::ReleaseFileScope::Recursive,
        &stored,
    )
    .unwrap();

    assert_eq!(
        reopened.track_count(),
        1,
        "the cleared binding read back from disk is the one the scan applies"
    );
    assert!(reopened.bound_sheets().is_empty());
}

/// A disc assignment is stored under the candidate's content hash, and the
/// next scan orders the discs by it rather than by cue filename.
#[tokio::test]
async fn a_disc_assignment_survives_a_relaunch() {
    use bae_import_base::folder_scanner::{
        collect_release_candidate_files_with_scope, CandidateFileEdits, SheetPlace,
        SheetPlaceEdits, StoredCandidateEdits,
    };

    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let tables = crate::ImportTables::new(db.clone());
    let folder = two_sheet_folder();
    let scanned = collect_release_candidate_files_with_scope(
        folder.path(),
        bae_import_base::ReleaseFileScope::Recursive,
        &StoredCandidateEdits::none(),
    )
    .unwrap();
    let root = folder.path().to_path_buf();
    tables.add_watched_import_folder(std::path::Path::new(&root)).await.unwrap();
    let generation = tables
        .begin_folder_scan(std::path::Path::new(&root), bae_import_base::VolumeKind::Local)
        .await
        .unwrap();
    let candidate = bae_import_base::folder_scanner::FolderCandidate {
        path: folder.path().to_path_buf(),
        file_root: folder.path().to_path_buf(),
        name: "Release".to_string(),
        files: scanned.clone(),
        watched_folder_path: std::path::PathBuf::from(&root),
        scope: bae_import_base::ReleaseFileScope::Recursive,
        file_edit_revision: 0,
        relative_folder: bae_import_base::RelativeFolder::root(),
        grouping: None,
    };
    tables
        .save_folder_scan_item(
            std::path::Path::new(&root),
            generation,
            &bae_import_base::folder_scanner::ScanItem::Valid(candidate),
        )
        .await
        .unwrap();
    tables.finish_folder_scan(std::path::Path::new(&root), generation, None).await.unwrap();

    // The rip named its sheets the other way round: `alpha.cue` is disc two.
    let mut sheet_places = SheetPlaceEdits::default();
    sheet_places
        .set("alpha.cue".to_string(), SheetPlace::On(bae_types::mediums::MediumSide::first_of(2)));
    sheet_places
        .set("beta.cue".to_string(), SheetPlace::On(bae_types::mediums::MediumSide::first_of(1)));
    let candidate_edits = CandidateFileEdits { sheet_places, ..Default::default() };
    let mut settled = scanned.clone();
    settled.apply_candidate_file_edits(&candidate_edits).unwrap();
    let hash = scanned.content_hash();
    let (metadata_revision, mut draft) = current_draft(&db, &hash).await;
    draft.tracks = bae_import_base::pane::blank_candidate_draft(&settled).tracks;
    crate::ImportTables::new(db.clone())
        .store_file_decisions(
            &as_read(&hash, metadata_revision),
            &bae_import_base::CandidateKey::folder(folder.path()),
            &candidate_edits,
            &[(bae_import_base::CandidateKey::folder(folder.path()), settled)],
            draft,
        )
        .await
        .unwrap();

    let current = current_edits(&tables, &scanned.content_hash()).await;
    assert_eq!(current.revision, 1);
    assert_eq!(
        current.sheet_places.get("alpha.cue"),
        Some(&SheetPlace::On(bae_types::mediums::MediumSide::first_of(2)))
    );

    // The next scan reads the stored decisions.
    let stored = crate::tests::known_of_root(&tables, folder.path()).await.0;
    let reopened = collect_release_candidate_files_with_scope(
        folder.path(),
        bae_import_base::ReleaseFileScope::Recursive,
        &stored,
    )
    .unwrap();
    assert_eq!(
        reopened
            .carving_sheets()
            .iter()
            .map(|sheet| (sheet.file.relative_path.as_str(), sheet.place))
            .collect::<Vec<_>>(),
        vec![
            ("alpha.cue", SheetPlace::On(bae_types::mediums::MediumSide::first_of(2))),
            ("beta.cue", SheetPlace::On(bae_types::mediums::MediumSide::first_of(1))),
        ],
    );
}

/// Two bound single-track sheets, each naming the audio beside it.
fn two_sheet_folder() -> TestFolder {
    let tmp = TestFolder::new();
    for stem in ["alpha", "beta"] {
        tmp.copy_fixture(
            bae_audio::test_fixtures::cue_flac_dir().join("Test Album.flac"),
            tmp.path().join(format!("{stem}.flac")),
        );
        tmp.write(
            tmp.path().join(format!("{stem}.cue")),
            format!(
                "PERFORMER \"Artist Name\"\nTITLE \"Album Title\"\n\
                 FILE \"{stem}.flac\" WAVE\n  TRACK 01 AUDIO\n    \
                 TITLE \"Track Title\"\n    INDEX 01 00:00:00\n",
            ),
        );
    }
    tmp
}
