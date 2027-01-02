//! A candidate's file-tag snapshot as stored, replaced and dropped.

pub use crate::test_fixtures::tagged::{scanned_tagged_candidate, tag_snapshot};
use crate::tests::*;
use bae_import_base::file_tag_snapshot::{FileObservation, FileTagFact, FileTagSnapshot};
use bae_import_base::folder_scanner::{InvalidCandidate, ScanItem};
use bae_store::Store;

/// How many file-tag rows the candidate at `key` holds: the reading's own row
/// and one row per file it was read from.
pub(crate) async fn stored_reading_rows(
    db: &Store,
    root: &std::path::Path,
    key: &bae_import_base::CandidateKey,
) -> (i64, i64) {
    let root = coven::path_bytes(root);
    let key = key.clone();
    db.read(move |sql| {
        let counts = super::super::test_reads::TagReadingCountsParams { root, candidate_path: key };
        let counts = bae_store::statement_row(&sql, &counts)?;
        let (readings, facts) = (counts.readings, counts.facts);
        Ok((readings, facts))
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn file_tag_snapshot_round_trips_with_its_candidate() {
    let (db, _tmp, root) = watched_root().await;
    let tables = crate::ImportTables::new(db.clone());
    let candidate = scanned_tagged_candidate(&db, &root).await;
    let key = bae_import_base::CandidateKey::folder(&candidate.path);

    let scanned = tables.load_candidate_file_tag_snapshot(&key).await.unwrap().unwrap();
    assert_eq!(scanned.entry.candidate.file_edit_revision, 0);

    let expected = tag_snapshot();
    assert!(tables.replace_candidate_file_tag_snapshot(&root, &key, &expected).await.unwrap());

    let loaded = tables.load_candidate_file_tag_snapshot(&key).await.unwrap().unwrap();
    assert_eq!(loaded.entry.candidate, candidate);
    assert_eq!(loaded.snapshot, Some(expected));
}

#[tokio::test]
async fn replacement_removes_every_prior_file_and_embedded_picture() {
    let (db, _tmp, root) = watched_root().await;
    let tables = crate::ImportTables::new(db.clone());
    let candidate = scanned_tagged_candidate(&db, &root).await;
    let key = bae_import_base::CandidateKey::folder(&candidate.path);
    tables.replace_candidate_file_tag_snapshot(&root, &key, &tag_snapshot()).await.unwrap();

    let replacement = FileTagSnapshot {
        files: vec![
            FileTagFact {
                pictures: Vec::new(),
                observation: FileObservation {
                    relative_path: "01.flac".to_string(),
                    size: 1_000,
                    modified_at_ns: 300,
                },
                tags: bae_import_base::file_tag_snapshot::TagReading::Stated(
                    bae_import_base::file_tag_snapshot::FileTags {
                        title: None,
                        track_artists: Vec::new(),
                        album_title: None,
                        album_artists: Vec::new(),
                        compilation: false,
                        years: Vec::new(),
                        numbers: bae_import_base::track_numbers::TrackNumbers {
                            disc: None,
                            track: None,
                        },
                        delivery: bae_import_base::file_tag_snapshot::DeliveryTags::none(),
                    },
                ),
            },
            FileTagFact {
                pictures: Vec::new(),
                observation: FileObservation {
                    relative_path: "02.flac".to_string(),
                    size: 2_000,
                    modified_at_ns: 400,
                },
                tags: bae_import_base::file_tag_snapshot::TagReading::Stated(
                    bae_import_base::file_tag_snapshot::FileTags {
                        title: None,
                        track_artists: Vec::new(),
                        album_title: None,
                        album_artists: Vec::new(),
                        compilation: false,
                        years: Vec::new(),
                        numbers: bae_import_base::track_numbers::TrackNumbers {
                            disc: None,
                            track: None,
                        },
                        delivery: bae_import_base::file_tag_snapshot::DeliveryTags::none(),
                    },
                ),
            },
        ],
        pictures: Vec::new(),
    };
    assert!(tables.replace_candidate_file_tag_snapshot(&root, &key, &replacement).await.unwrap());

    let loaded = tables.load_candidate_file_tag_snapshot(&key).await.unwrap().unwrap();
    assert_eq!(loaded.snapshot, Some(replacement));
}

/// A scan that finds the same files keeps the stored reading: it was taken
/// from the files that the scan found.
#[tokio::test]
async fn a_rescan_that_finds_the_same_files_keeps_the_reading() {
    let (db, _tmp, root) = watched_root().await;
    let tables = crate::ImportTables::new(db.clone());
    let candidate = scanned_tagged_candidate(&db, &root).await;
    let key = bae_import_base::CandidateKey::folder(&candidate.path);
    let stored = tag_snapshot();
    tables.replace_candidate_file_tag_snapshot(&root, &key, &stored).await.unwrap();

    let current_generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables
        .save_folder_scan_item(&root, current_generation, &ScanItem::Valid(candidate))
        .await
        .unwrap();
    tables.finish_folder_scan(&root, current_generation, None).await.unwrap();

    let loaded = tables.load_candidate_file_tag_snapshot(&key).await.unwrap().unwrap();
    assert_eq!(loaded.entry.generation, current_generation);
    assert_eq!(loaded.entry.candidate.file_edit_revision, 0);
    assert_eq!(loaded.snapshot, Some(stored));
}

/// A reading of other audio files than the candidate holds, by their paths or
/// their sizes, replaces nothing.
#[tokio::test]
async fn a_reading_of_other_audio_files_replaces_nothing() {
    let (db, _tmp, root) = watched_root().await;
    let tables = crate::ImportTables::new(db.clone());
    let candidate = scanned_tagged_candidate(&db, &root).await;
    let key = bae_import_base::CandidateKey::folder(&candidate.path);
    let stored = tag_snapshot();
    tables.replace_candidate_file_tag_snapshot(&root, &key, &stored).await.unwrap();

    let mut fewer = stored.clone();
    fewer.files.pop();
    let mut resized = stored.clone();
    resized.files[0].observation.size += 1;
    let mut renamed = stored.clone();
    renamed.files[0].observation.relative_path = "03.flac".into();
    for other in [fewer, resized, renamed] {
        assert!(!tables.replace_candidate_file_tag_snapshot(&root, &key, &other).await.unwrap());
    }

    let loaded = tables.load_candidate_file_tag_snapshot(&key).await.unwrap().unwrap();
    assert_eq!(loaded.snapshot, Some(stored));
}

#[tokio::test]
async fn failed_whole_replacement_preserves_the_previous_snapshot() {
    let (db, _tmp, root) = watched_root().await;
    let tables = crate::ImportTables::new(db.clone());
    let candidate = scanned_tagged_candidate(&db, &root).await;
    let key = bae_import_base::CandidateKey::folder(&candidate.path);
    let stored = tag_snapshot();
    tables.replace_candidate_file_tag_snapshot(&root, &key, &stored).await.unwrap();

    let mut invalid = stored.clone();
    invalid.files[0].observation.modified_at_ns = -1;
    assert!(tables.replace_candidate_file_tag_snapshot(&root, &key, &invalid).await.is_err());

    assert_eq!(
        tables.load_candidate_file_tag_snapshot(&key).await.unwrap().unwrap().snapshot,
        Some(stored)
    );
}

/// A folder that fails validation on a later pass — a zero-byte track among
/// its audio — is stored as an invalid candidate, which carries no files at all.
/// The reading stored for the release it used to be was taken from files that
/// row does not have, so it goes with the row it belonged to.
#[tokio::test]
async fn a_candidate_that_turns_invalid_drops_the_reading_it_carried() {
    let (db, _tmp, root) = watched_root().await;
    let tables = crate::ImportTables::new(db.clone());
    let candidate = scanned_tagged_candidate(&db, &root).await;
    let key = bae_import_base::CandidateKey::folder(&candidate.path);
    tables.replace_candidate_file_tag_snapshot(&root, &key, &tag_snapshot()).await.unwrap();
    assert_eq!(stored_reading_rows(&db, &root, &key).await, (1, 2));

    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables
        .save_folder_scan_item(
            &root,
            generation,
            &ScanItem::Invalid(InvalidCandidate {
                path: candidate.path.clone(),
                name: candidate.name.clone(),
                watched_folder_path: root.clone(),
                relative_folder: candidate.relative_folder.clone(),
                grouping: None,
                files: vec![bae_import_base::folder_scanner::SkippedFile::empty_track(
                    &candidate.path,
                    "02.flac",
                )],
                tags: None,
            }),
        )
        .await
        .unwrap();
    tables.finish_folder_scan(&root, generation, None).await.unwrap();

    assert_eq!(stored_reading_rows(&db, &root, &key).await, (0, 0));
}

/// The same rule where the folder stays a release: a pass that finds different
/// audio than the reading was taken from stores the files it found, and the
/// reading, which describes files that are no longer the candidate's, does not
/// come across with it.
#[tokio::test]
async fn a_rescan_that_finds_other_audio_drops_the_reading_it_carried() {
    let (db, _tmp, root) = watched_root().await;
    let tables = crate::ImportTables::new(db.clone());
    let candidate = scanned_tagged_candidate(&db, &root).await;
    let key = bae_import_base::CandidateKey::folder(&candidate.path);
    tables.replace_candidate_file_tag_snapshot(&root, &key, &tag_snapshot()).await.unwrap();
    assert_eq!(stored_reading_rows(&db, &root, &key).await, (1, 2));

    let mut without_second_file = candidate.clone();
    without_second_file.files.files.pop();
    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    // A write that brings no reading of its own, which keeps the stored one
    // only for the audio it was read from.
    let without_a_reading =
        crate::folder_scans::FolderEntryToWrite::Release(crate::folder_scans::ScanItemToWrite {
            item: ScanItem::Valid(without_second_file),
            seed: crate::folder_scans::ScanItemSeed::Tags(None),
            folder_date: None,
        });
    tables
        .save_folder_scan_items(
            &root,
            generation,
            vec![without_a_reading],
            crate::FoundReleases::Leave,
        )
        .await
        .unwrap();
    tables.finish_folder_scan(&root, generation, None).await.unwrap();

    assert_eq!(stored_reading_rows(&db, &root, &key).await, (0, 0));
}
