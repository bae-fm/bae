//! One candidate's whole state saved as a unit.

use crate::folder_scans::tag_snapshot::tests::*;
use crate::test_library::*;
use crate::tests::*;
use bae_catalogs::catalog::LookupCatalog;
use bae_import_base::folder_scanner::FolderCandidate;
use bae_import_base::MetadataProvenance;

fn save_expectation(
    candidate: &FolderCandidate,
    preparation: &crate::preparations::CandidatePreparation,
) -> crate::CandidateSaveExpectation {
    crate::CandidateSaveExpectation {
        edit_revision: preparation.file_edits.revision,
        metadata_revision: preparation.metadata_revision,
        editing: Some(bae_import_base::CandidateKey::folder(&candidate.path)),
    }
}

#[tokio::test]
async fn superseded_preparation_leaves_snapshot_facts_and_cover_unchanged() {
    let (db, _tmp, root) = watched_root().await;
    let tables = crate::ImportTables::new(db.clone());
    let (candidate, generation) = scanned_tagged_candidate(&db, &root).await;
    let key = bae_import_base::CandidateKey::folder(&candidate.path);
    let hash = candidate.files.content_hash();
    let reading = tag_snapshot(generation, 0);
    tables.replace_candidate_file_tag_snapshot(&root, &key, &reading).await.unwrap();
    let mut stale =
        tables.load_candidate_preparation(&hash).await.unwrap().unwrap().stored().unwrap();
    let expected = save_expectation(&candidate, &stale);
    crate::import_state::tests::PaneControls::new(&db, &key)
        .type_field(&hash, bae_import_base::CandidateEditField::AlbumTitle, "Newer album")
        .await
        .unwrap();
    let before = tables.load_candidate_preparation(&hash).await.unwrap().unwrap().stored().unwrap();
    stale.metadata_revision += 1;
    let mut replacement = reading.clone();
    let bae_import_base::file_tag_snapshot::TagReading::Stated(tags) =
        &mut replacement.files[0].tags
    else {
        panic!("the reading's first file states its tags");
    };
    tags.title = Some("Stale title".into());
    replacement.pictures[0].data = vec![9, 8, 7];
    let result = tables
        .save_candidate_preparation(
            stale,
            expected,
            crate::CandidateSaveExtras {
                file_tag_snapshot: Some(replacement),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(matches!(result, crate::CandidateSaved::Superseded));
    assert_eq!(
        tables.load_candidate_preparation(&hash).await.unwrap().unwrap().stored().unwrap(),
        before
    );
    assert_eq!(
        tables.load_candidate_file_tag_snapshot(&key).await.unwrap().unwrap().snapshot,
        Some(reading)
    );
}

#[tokio::test]
async fn preparation_reshape_stores_complete_tags_after_their_file_rows() {
    let (db, _tmp, root) = watched_root().await;
    let tables = crate::ImportTables::new(db.clone());
    let (candidate, generation) = scanned_tagged_candidate(&db, &root).await;
    let key = bae_import_base::CandidateKey::folder(&candidate.path);
    let hash = candidate.files.content_hash();
    let mut prep =
        tables.load_candidate_preparation(&hash).await.unwrap().unwrap().stored().unwrap();
    let expected = save_expectation(&candidate, &prep);
    prep.file_edits.revision += 1;
    prep.metadata_revision += 1;
    let reading = tag_snapshot(generation, prep.file_edits.revision);
    let result = tables
        .save_candidate_preparation(
            prep,
            expected,
            crate::CandidateSaveExtras {
                file_tag_snapshot: Some(reading.clone()),
                reshaped_files: Some(vec![(key.clone(), candidate.files)]),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(matches!(result, crate::CandidateSaved::Landed(_)));
    let stored = tables.load_candidate_file_tag_snapshot(&key).await.unwrap().unwrap();
    assert_eq!(stored.entry.candidate.file_edit_revision, 1);
    assert_eq!(stored.snapshot, Some(reading));
    assert_eq!(stored_reading_rows(&db, &root, &key).await, (1, 2));
}

#[tokio::test]
async fn one_statement_reads_a_whole_preparation() {
    let (db, _tmp, root) = watched_root().await;
    let tables = crate::ImportTables::new(db.clone());
    let candidate = scanned(&db, &root, "Album").await;
    save_verdict(&db, &candidate, "mb-verdict").await;
    let key = bae_import_base::CandidateKey::folder(&candidate.path);
    let hash = candidate.files.content_hash();
    tables.set_candidate_album_pick(&key, bae_import_base::AlbumPick::New).await.unwrap();

    let counter = db.track_work_for_test().await.unwrap();
    let read = tables.load_candidate_preparation(&hash).await.unwrap().expect("it is stored");
    assert_eq!(counter.take().app_read_statements, 1);
    let crate::CandidatePreparationRead::Stored(stored) = read else {
        panic!("the candidate holds a draft");
    };
    assert!(stored.preparation.identification.is_some());
    assert_eq!(stored.album_pick, bae_import_base::AlbumPick::New);

    let counter = db.track_work_for_test().await.unwrap();
    tables
        .load_candidate_preparation_with_shared_album(&hash)
        .await
        .unwrap()
        .expect("it is stored");
    // The preparation and the shared album, in one snapshot.
    assert_eq!(counter.take().app_read_statements, 2);

    let counter = db.track_work_for_test().await.unwrap();
    tables.load_blank_draft(&hash).await.unwrap().expect("the folder has a blank draft");
    assert_eq!(counter.take().app_read_statements, 1);
}

#[tokio::test]
async fn one_statement_answers_which_files_hold_a_verdict() {
    let (db, _tmp, root) = watched_root().await;
    let tables = crate::ImportTables::new(db.clone());
    let candidate = scanned(&db, &root, "Album").await;
    let key = bae_import_base::CandidateKey::folder(&candidate.path);
    let held = bae_import_base::CandidateFiles::of(&candidate);
    let decided_since = bae_import_base::CandidateFiles { file_edit_revision: 1, ..held.clone() };
    let files = [held.clone(), decided_since];

    for stored in [false, true] {
        if stored {
            save_verdict(&db, &candidate, "mb-verdict").await;
        }
        let counter = db.track_work_for_test().await.unwrap();
        let found = tables.answered_files(&files).await.unwrap();
        assert_eq!(counter.take().app_read_statements, 1);
        assert_eq!(found, stored.then(|| held.clone()).into_iter().collect());

        let counter = db.track_work_for_test().await.unwrap();
        assert_eq!(tables.automatic_run_owed(&key).await.unwrap(), !stored);
        assert_eq!(counter.take().app_read_statements, 1);
    }
}

/// A file-tag reading is taken from the audio its stamp names, so one that
/// misses a file of it, or names a cover outside it, is a bug of bae's own:
/// the save fails with the bug the store reports.
#[tokio::test]
async fn a_save_of_a_tag_reading_outside_its_audio_is_a_bug() {
    for (invalid_cover, said) in
        [(false, "does not cover"), (true, "names a picture it does not hold")]
    {
        let (db, _tmp, heard) =
            bae_store::test_fixtures::temp_db_hearing_bugs(crate::TEST_SCHEMA).await;
        let root = bae_import_base::watched_path::host_root("/music");
        let tables = crate::ImportTables::new(db.clone());
        let (candidate, generation) = scanned_tagged_candidate(&db, &root).await;
        let key = bae_import_base::CandidateKey::folder(&candidate.path);
        let hash = candidate.files.content_hash();
        let original = tag_snapshot(generation, 0);
        tables.replace_candidate_file_tag_snapshot(&root, &key, &original).await.unwrap();
        let before =
            tables.load_candidate_preparation(&hash).await.unwrap().unwrap().stored().unwrap();
        let expected = save_expectation(&candidate, &before);
        let mut prep = before.clone();
        prep.metadata_revision += 1;
        let mut invalid = original.clone();
        if invalid_cover {
            invalid.files[0].pictures[0].hash = "unheld".into();
        } else {
            invalid.files.pop();
        }

        let failed = tables
            .save_candidate_preparation(
                prep,
                expected,
                crate::CandidateSaveExtras {
                    file_tag_snapshot: Some(invalid),
                    ..Default::default()
                },
            )
            .await
            .unwrap_err();

        let bug = the_reported_bug(&heard, &failed);
        assert!(bug.contains(said), "{bug}");
    }
}

/// A pick of a release nothing stored is refused and leaves nothing behind.
#[tokio::test]
async fn a_pick_of_a_release_nothing_stored_is_refused() {
    let (db, _tmp, root) = watched_root().await;
    let tables = crate::ImportTables::new(db.clone());
    let candidate = scanned(&db, &root, "Album").await;
    save_verdict(&db, &candidate, "mb-verdict").await;
    let draft = tables
        .load_import_candidate_pane_rows(&candidate.files.content_hash())
        .await
        .unwrap()
        .draft
        .release_edit();
    crate::ImportTables::new(db.clone())
        .replace_metadata(
            &candidate.files.content_hash(),
            &bae_import_base::CandidateKey::folder(&candidate.path),
            &draft,
            Some(&MetadataProvenance::ExternalRelease {
                record: bae_catalogs::records::LookupRef::new(
                    LookupCatalog::MusicBrainz,
                    "mb-never-fetched".to_string(),
                ),
            }),
            &[],
        )
        .await
        .expect_err("a pick of a release nothing stored is refused");

    let hash = candidate.files.content_hash();
    let stored = tables.load_candidate_preparation(&hash).await.unwrap().unwrap().stored().unwrap();
    assert_eq!(stored.metadata.provenance, None, "the refused pick left nothing behind");
}

/// A preparation whose author could not have read its draft from where it
/// says is refused as that contradiction, before any row moves.
#[tokio::test]
async fn a_preparation_whose_author_contradicts_its_provenance_is_refused() {
    let (db, _tmp, root) = watched_root().await;
    let tables = crate::ImportTables::new(db.clone());
    let (candidate, _generation) = scanned_tagged_candidate(&db, &root).await;
    let hash = candidate.files.content_hash();
    let before = tables.load_candidate_preparation(&hash).await.unwrap().unwrap().stored().unwrap();
    let expected = save_expectation(&candidate, &before);
    let mut prep = before.clone();
    prep.metadata_revision += 1;
    prep.author = bae_import_base::MetadataAuthor::Nobody;
    prep.metadata.provenance = Some(MetadataProvenance::FileMetadata);

    let error = tables
        .save_candidate_preparation(prep, expected, crate::CandidateSaveExtras::default())
        .await
        .expect_err("nobody reads a draft from the files' tags");

    assert!(
        matches!(
            &error,
            bae_import_base::ImportError::Provenance {
                contradiction: bae_import_base::ProvenanceContradiction {
                    author: bae_import_base::MetadataAuthor::Nobody,
                    provenance: Some(MetadataProvenance::FileMetadata),
                },
                ..
            }
        ),
        "{error:?}"
    );
    assert_eq!(
        tables.load_candidate_preparation(&hash).await.unwrap().unwrap().stored().unwrap(),
        before
    );
}

/// A run's verdict that keeps a cover its scan does not hold is refused as
/// that cover's refusal, and nothing of it lands.
#[tokio::test]
async fn a_run_verdict_keeping_a_cover_the_scan_does_not_hold_is_refused_as_the_cover() {
    let (db, _tmp, root) = watched_root().await;
    let tables = crate::ImportTables::new(db.clone());
    let (candidate, _generation) = scanned_tagged_candidate(&db, &root).await;
    let hash = candidate.files.content_hash();
    let before = tables.load_candidate_preparation(&hash).await.unwrap().unwrap().stored().unwrap();
    let expected = save_expectation(&candidate, &before);
    let mut prep = before.clone();
    prep.metadata_revision += 1;
    prep.metadata.cover =
        Some(bae_import_base::cover_art::PreparedCover::Local("gone.jpg".to_string()));

    let error = tables
        .save_run_verdict(
            prep,
            expected,
            crate::CandidateSaveExtras::default(),
            bae_import_base::CandidateKey::folder(&candidate.path),
            bae_import_base::IdentifyRunId::for_test(1),
        )
        .await
        .expect_err("the scan stored no gone.jpg");

    assert!(
        matches!(&error, bae_import_base::ImportError::Cover(bae_import_base::CoverRefusal::NotInFolder { file_id }) if file_id == "gone.jpg"),
        "{error:?}"
    );
    assert_eq!(
        tables.load_candidate_preparation(&hash).await.unwrap().unwrap().stored().unwrap(),
        before
    );
}

/// A file-tag reading taken at another revision of the candidate's files
/// than the save writes is refused as the candidate having changed, and
/// nothing of the save lands.
#[tokio::test]
async fn a_tag_reading_of_another_file_revision_refuses_the_save_as_changed() {
    let (db, _tmp, root) = watched_root().await;
    let tables = crate::ImportTables::new(db.clone());
    let (candidate, generation) = scanned_tagged_candidate(&db, &root).await;
    let hash = candidate.files.content_hash();
    let before = tables.load_candidate_preparation(&hash).await.unwrap().unwrap().stored().unwrap();
    let expected = save_expectation(&candidate, &before);
    let mut prep = before.clone();
    prep.metadata_revision += 1;
    let reading = tag_snapshot(generation, prep.file_edits.revision + 1);

    let error = tables
        .save_candidate_preparation(
            prep,
            expected,
            crate::CandidateSaveExtras { file_tag_snapshot: Some(reading), ..Default::default() },
        )
        .await
        .expect_err("the reading is of other files than the save writes");

    assert!(
        matches!(&error, bae_import_base::ImportError::Preparation(bae_import_base::candidate_standing::PreparationRefusal::TagsChanged(key)) if *key == bae_import_base::CandidateKey::folder(&candidate.path)),
        "{error:?}"
    );
    assert_eq!(
        tables.load_candidate_preparation(&hash).await.unwrap().unwrap().stored().unwrap(),
        before
    );
}
