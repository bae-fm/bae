//! Each candidate's standing as the standings table stores and reads it back.

use crate::import_state::tests::*;
use crate::tests::*;
use bae_import_base::candidate_standing::{
    IdentificationChange, IdentificationStage, QueuePlace, StoredIdentification, StoredImport,
    StoredStanding,
};
use bae_import_base::folder_scanner::CandidateFileEdits;
use bae_import_base::watched_path::host_root;
use bae_import_base::Admission;
use bae_import_base::CandidateFiles;
use bae_import_base::CandidateKey;
use bae_import_base::IdentifyRunId;
use bae_import_base::SaveFailure;
use bae_store::test_fixtures::empty_db;
use bae_store::DbError;
use bae_store::Store;

/// `key`'s release scanned under `/music`, as the scan stores it.
async fn scanned(db: &Store, key: &bae_import_base::CandidateKey) {
    let tables = crate::ImportTables::new(db.clone());
    scan_key(&tables, &host_root("/music"), key).await;
}

/// The files the scan identifies `key`'s release as.
fn files_of(key: &bae_import_base::CandidateKey) -> CandidateFiles {
    CandidateFiles {
        content_hash: key_candidate(&host_root("/music"), key).files.content_hash(),
        file_edit_revision: 0,
    }
}

fn run(number: u64) -> IdentifyRunId {
    IdentifyRunId::for_test(number)
}

/// Apply `changes` to `key` one write each.
async fn change(
    db: &Store,
    key: &bae_import_base::CandidateKey,
    changes: Vec<IdentificationChange>,
) {
    let tables = crate::ImportTables::new(db.clone());
    for change in changes {
        tables.change_candidate_identifications(vec![(key.clone(), change)]).await.unwrap();
    }
}

/// Every stage a candidate's identification can reach, and every standing of
/// its import, reads back as the change that reached it left it.
#[tokio::test]
async fn every_standing_reads_back_as_written() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let tables = crate::ImportTables::new(db.clone());
    let admit = |key: &str| {
        IdentificationChange::admit_for_test(
            files_of(&bae_import_base::CandidateKey::test_rooted(key)),
            Admission::Requested,
        )
    };
    let taken = || IdentificationChange::Taken { run: run(1) };
    let start = || IdentificationChange::RunStarted { run: run(1) };
    let waiting = |run| IdentificationStage::Queued {
        admission: Admission::Requested,
        place: QueuePlace::of_number(1),
        run,
    };
    let answer = |reads_pick| IdentificationChange::RunAnswered { run: run(1), reads_pick };
    let fail = |key: &str, failure| IdentificationChange::AnswerFailed {
        files: files_of(&bae_import_base::CandidateKey::test_rooted(key)),
        run: run(1),
        failure,
    };
    let not_written = SaveFailure::NotWritten { error: "the disk is full".to_string() };
    let inapplicable = SaveFailure::Inapplicable { error: "a track has no title".to_string() };
    let cases = [
        ("/music/Queued", vec![admit("/music/Queued")], waiting(None)),
        ("/music/Taken", vec![admit("/music/Taken"), taken()], waiting(Some(run(1)))),
        (
            "/music/Running",
            vec![admit("/music/Running"), taken(), start()],
            IdentificationStage::Running { run: run(1) },
        ),
        (
            "/music/Finalizing",
            vec![admit("/music/Finalizing"), taken(), start(), answer(false)],
            IdentificationStage::Finalizing { run: run(1) },
        ),
        (
            "/music/Asked",
            vec![
                admit("/music/Asked"),
                taken(),
                start(),
                answer(true),
                IdentificationChange::ImportAsked,
            ],
            IdentificationStage::ReadingPick { run: run(1), import_asked: true },
        ),
        (
            "/music/Not Written",
            vec![fail("/music/Not Written", not_written.clone())],
            IdentificationStage::Failed { failure: not_written },
        ),
        (
            "/music/Inapplicable",
            vec![fail("/music/Inapplicable", inapplicable.clone())],
            IdentificationStage::Failed { failure: inapplicable },
        ),
    ];
    for (key, changes, stage) in cases {
        let key = &bae_import_base::CandidateKey::test_rooted(key);
        scanned(&db, key).await;
        change(&db, key, changes).await;
        assert_eq!(
            tables.load_candidate_standing(key).await.unwrap(),
            StoredStanding {
                identification: Some(StoredIdentification { files: files_of(key), stage }),
                import: None,
            },
            "{key}"
        );
    }

    let key = &bae_import_base::CandidateKey::test_rooted("/music/Import");
    tables.claim_candidate_import(key, "import-1", None).await.unwrap();
    for step in [
        bae_import_base::ImportStep::Preparing(bae_import_base::PrepareStep::Queued),
        bae_import_base::ImportStep::Preparing(bae_import_base::PrepareStep::ValidatingSourceFiles),
        bae_import_base::ImportStep::Running(bae_import_base::ImportPhase::MeasuringLoudness),
        bae_import_base::ImportStep::Running(bae_import_base::ImportPhase::Finalizing),
    ] {
        tables.move_candidate_import(key, "import-1", Some(step)).await.unwrap();
        assert_eq!(
            tables.load_candidate_standing(key).await.unwrap(),
            StoredStanding {
                identification: None,
                import: Some(StoredImport { import_id: "import-1".to_string(), step }),
            }
        );
    }
}

/// A candidate nothing is running for has no row: ending the last thing
/// going for it removes the row it had.
#[tokio::test]
async fn nothing_running_removes_the_row() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let tables = crate::ImportTables::new(db.clone());
    let key = &bae_import_base::CandidateKey::test_rooted("/music/Album");
    scanned(&db, key).await;
    change(
        &db,
        key,
        vec![IdentificationChange::admit_for_test(files_of(key), Admission::Automatic)],
    )
    .await;
    tables.claim_candidate_import(key, "import-1", None).await.unwrap();

    change(&db, key, vec![IdentificationChange::Withdraw]).await;
    assert_eq!(tables.load_candidate_standing(key).await.unwrap().identification, None);
    tables.move_candidate_import(key, "import-1", None).await.unwrap();

    assert!(tables.load_candidate_standings().await.unwrap().is_empty());
    assert_eq!(tables.load_candidate_standing(key).await.unwrap(), StoredStanding::default());
}

/// A second claim on a candidate an import owns is refused by the row, and
/// changes nothing — the identification change asked with it included.
#[tokio::test]
async fn a_claim_while_another_stands_is_refused_whole() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let tables = crate::ImportTables::new(db.clone());
    let key = &bae_import_base::CandidateKey::test_rooted("/music/Album");
    scanned(&db, key).await;
    change(
        &db,
        key,
        vec![
            IdentificationChange::admit_for_test(files_of(key), Admission::Requested),
            IdentificationChange::Taken { run: run(1) },
            IdentificationChange::RunStarted { run: run(1) },
        ],
    )
    .await;
    tables.claim_candidate_import(key, "import-1", None).await.unwrap();
    let claimed = tables.load_candidate_standing(key).await.unwrap();

    assert_eq!(
        tables
            .claim_candidate_import(key, "import-2", Some(IdentificationChange::Cancelled))
            .await
            .unwrap(),
        crate::ImportClaim::Refused
    );
    assert_eq!(tables.load_candidate_standing(key).await.unwrap(), claimed);
}

/// Clearing the table, as the library opens, removes every standing.
#[tokio::test]
async fn clearing_removes_every_standing() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let tables = crate::ImportTables::new(db.clone());
    for key in ["/music/One", "/music/Two"] {
        let key = &bae_import_base::CandidateKey::test_rooted(key);
        scanned(&db, key).await;
        change(
            &db,
            key,
            vec![IdentificationChange::admit_for_test(files_of(key), Admission::Automatic)],
        )
        .await;
    }
    tables
        .claim_candidate_import(
            &bae_import_base::CandidateKey::test_rooted("/music/Two"),
            "import-1",
            None,
        )
        .await
        .unwrap();
    tables.clear_candidate_standings().await.unwrap();

    assert!(tables.load_candidate_standings().await.unwrap().is_empty());
}

// ── The identification batch's count ────────────────────────────────────────
//
// The count reads one row, which the batch's triggers keep in the write that
// changes a batch row. After every kind of write that changes an
// identification, the row is what a full count of the batch's rows says.

/// The count reads `(ended, admitted)`, which is what a full count of the
/// batch's rows says, and its admitted less its ended is every standing a
/// full count finds waiting, running or having its answer written.
async fn assert_batch(db: &Store, expected: (u32, u32), after: &str) {
    let tables = crate::ImportTables::new(db.clone());
    let (ended, admitted, _) = tables.load_import_progress().await.unwrap();
    assert_eq!((ended, admitted), expected, "the count after {after}");
    let (full, in_flight) = db
        .read(|sql| {
            let totals = bae_store::statement_row(&sql, &super::test_reads::BatchTotalsParams {})?;
            let full = (totals.ended, totals.batches);
            let in_flight = bae_store::statement_row(
                &sql,
                &super::test_reads::IdentificationsInFlightParams {},
            )?
            .held;
            Ok::<_, DbError>((full, in_flight))
        })
        .await
        .unwrap();
    assert_eq!(full, expected, "the batch's rows after {after}");
    assert_eq!(admitted - ended, in_flight, "the identifications in flight after {after}");
}

/// Every kind of write that changes an identification moves the batch's count
/// to what a full count of its rows says: a candidate admitted with none in
/// flight joins, a second admission of one in flight changes nothing, one that
/// ended and is admitted again takes back its ending, each ending counts once,
/// and the row goes with the batch's last ending, a claim's or a clear's
/// included.
#[tokio::test]
async fn the_batch_row_matches_a_full_count_after_every_write() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let tables = crate::ImportTables::new(db.clone());
    let one = &bae_import_base::CandidateKey::test_rooted("/music/One");
    let two = &bae_import_base::CandidateKey::test_rooted("/music/Two");
    let three = &bae_import_base::CandidateKey::test_rooted("/music/Three");
    for key in [one, two, three] {
        scanned(&db, key).await;
    }
    let admit = |key: &CandidateKey| {
        IdentificationChange::admit_for_test(files_of(key), Admission::Automatic)
    };
    let take = |number| IdentificationChange::Taken { run: run(number) };
    let start = |number| IdentificationChange::RunStarted { run: run(number) };
    let not_written = || SaveFailure::NotWritten { error: "the disk is full".to_string() };
    assert_batch(&db, (0, 0), "nothing admitted").await;

    tables
        .change_candidate_identifications(vec![
            (one.clone(), admit(one)),
            (two.clone(), admit(two)),
            (three.clone(), admit(three)),
        ])
        .await
        .unwrap();
    assert_batch(&db, (0, 3), "three admitted in one write").await;

    let steps: Vec<(&CandidateKey, IdentificationChange, (u32, u32), &str)> = vec![
        (one, admit(one), (0, 3), "an admission over one queued"),
        (one, take(1), (0, 3), "the queue taking it"),
        (one, start(1), (0, 3), "a run starting"),
        (one, admit(one), (0, 3), "an admission over one running"),
        (one, take(2), (0, 3), "the queue taking it"),
        (one, start(2), (0, 3), "the second run starting"),
        (
            one,
            IdentificationChange::RunAnswered { run: run(2), reads_pick: true },
            (0, 3),
            "an answer whose pick is read",
        ),
        (one, IdentificationChange::ImportAsked, (0, 3), "an import asked of the pick"),
        (one, IdentificationChange::AnswerEnded { run: run(2) }, (1, 3), "the answer's end"),
        (two, IdentificationChange::Withdraw, (2, 3), "a withdrawal"),
        (two, admit(two), (1, 3), "an ended one admitted again"),
        (two, take(7), (1, 3), "the queue taking it"),
        (
            two,
            IdentificationChange::StartFailed { run: run(7), failure: not_written() },
            (2, 3),
            "a start that failed",
        ),
        (two, admit(two), (1, 3), "a failed one admitted again"),
        (two, take(3), (1, 3), "the queue taking it"),
        (two, start(3), (1, 3), "its run starting"),
        (
            two,
            IdentificationChange::AnswerFailed {
                files: files_of(two),
                run: run(3),
                failure: not_written(),
            },
            (2, 3),
            "an answer that failed",
        ),
        (
            two,
            IdentificationChange::AnswerFailed {
                files: files_of(two),
                run: run(3),
                failure: not_written(),
            },
            (2, 3),
            "a failure over a failure",
        ),
        (one, IdentificationChange::Withdraw, (2, 3), "a withdrawal of nothing queued"),
        (three, take(4), (2, 3), "the queue taking it"),
        (three, start(4), (2, 3), "the last one's run starting"),
        (three, IdentificationChange::RunEnded { run: run(5) }, (2, 3), "another run's end"),
        (
            three,
            IdentificationChange::RunAnswered { run: run(4), reads_pick: false },
            (2, 3),
            "an answer being written",
        ),
        (three, IdentificationChange::Cancelled, (0, 0), "the batch's last ending"),
        (one, admit(one), (0, 1), "an admission after the batch ended"),
        (one, take(6), (0, 1), "the queue taking it"),
        (one, start(6), (0, 1), "its run starting"),
        (one, IdentificationChange::RunEnded { run: run(6) }, (0, 0), "its run's end"),
        (two, admit(two), (0, 1), "an admission"),
        (
            two,
            IdentificationChange::ScanHolds { files: Some(files_of(two)) },
            (0, 1),
            "the scan holding the same files",
        ),
        (two, IdentificationChange::ScanHolds { files: None }, (0, 0), "the scan dropping it"),
        (three, admit(three), (0, 1), "an admission"),
        (three, IdentificationChange::Ended, (0, 0), "a person's decision"),
    ];
    for (key, change, expected, after) in steps {
        tables.change_candidate_identifications(vec![(key.clone(), change)]).await.unwrap();
        assert_batch(&db, expected, after).await;
    }

    tables
        .change_candidate_identifications(vec![
            (one.clone(), admit(one)),
            (two.clone(), admit(two)),
        ])
        .await
        .unwrap();
    assert_batch(&db, (0, 2), "two admitted").await;
    tables
        .claim_candidate_import(one, "import-1", Some(IdentificationChange::Ended))
        .await
        .unwrap();
    assert_batch(&db, (1, 2), "a claim that ends its identification").await;
    let share = db.read_row(super::test_reads::IdentifiedShareParams {}).await.unwrap();
    assert_eq!(share.identified_fraction, 0.5);
    tables.claim_candidate_import(three, "import-2", None).await.unwrap();
    assert_batch(&db, (1, 2), "a claim that changes no identification").await;
    tables.move_candidate_import(one, "import-1", None).await.unwrap();
    assert_batch(&db, (1, 2), "an import's end").await;
    tables.clear_candidate_standings().await.unwrap();
    assert_batch(&db, (0, 0), "the clear as the library opens").await;

    tables.change_candidate_identifications(vec![(two.clone(), admit(two))]).await.unwrap();
    assert_batch(&db, (0, 1), "an admission after the clear").await;
}

/// The count reads the batch's one count row by its key, however many folders
/// the batch holds.
#[tokio::test]
async fn the_count_reads_one_row_by_its_key() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let plan = db
        .read(|sql| {
            Ok(bae_store::test_fixtures::query_plan::plan_of(
                &sql,
                &super::ImportProgressNowParams {},
            )?)
        })
        .await
        .unwrap();
    let batch: Vec<&String> = plan.iter().filter(|step| step.contains("batch")).collect();
    assert_eq!(batch, ["SEARCH batch USING INTEGER PRIMARY KEY (rowid=?) LEFT-JOIN"], "{plan:?}");
}

/// How many imports the import counts' live query counts in flight.
async fn imports_in_flight(db: &Store) -> u32 {
    let tables = crate::ImportTables::new(db.clone());
    tables.subscribe_import_progress().next_inline().await.expect("the query stays open").unwrap().2
}

/// The imports in flight are the rows an import holds, whatever it has
/// reached: a candidate only being identified is not one, and an import's
/// ending takes its row out.
#[tokio::test]
async fn the_imports_in_flight_are_the_rows_an_import_holds() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let tables = crate::ImportTables::new(db.clone());
    for key in ["/music/One", "/music/Two", "/music/Three"] {
        let key = &bae_import_base::CandidateKey::test_rooted(key);
        scanned(&db, key).await;
        change(
            &db,
            key,
            vec![IdentificationChange::admit_for_test(files_of(key), Admission::Automatic)],
        )
        .await;
    }
    assert_eq!(imports_in_flight(&db).await, 0);

    tables
        .claim_candidate_import(
            &bae_import_base::CandidateKey::test_rooted("/music/One"),
            "import-1",
            None,
        )
        .await
        .unwrap();
    tables
        .claim_candidate_import(
            &bae_import_base::CandidateKey::test_rooted("/music/Two"),
            "import-2",
            None,
        )
        .await
        .unwrap();
    tables
        .move_candidate_import(
            &bae_import_base::CandidateKey::test_rooted("/music/Two"),
            "import-2",
            Some(bae_import_base::ImportStep::Running(bae_import_base::ImportPhase::Finalizing)),
        )
        .await
        .unwrap();
    assert_eq!(imports_in_flight(&db).await, 2);

    tables
        .move_candidate_import(
            &bae_import_base::CandidateKey::test_rooted("/music/One"),
            "import-1",
            None,
        )
        .await
        .unwrap();
    assert_eq!(imports_in_flight(&db).await, 1);
}

// ── A candidate's standing ends with the candidate ──────────────────────────
//
// Each scan write that removes a candidate or reads it with other files ends
// that candidate's identification in the same write, by key, and moves the
// identification count with it. An import's claim outlives it.

/// Put the candidate at `key` with `files` on the identification queue.
async fn admitted(
    db: &Store,
    key: &bae_import_base::CandidateKey,
    files: bae_import_base::CandidateFiles,
) {
    let tables = crate::ImportTables::new(db.clone());
    tables
        .change_candidate_identifications(vec![(
            key.clone(),
            IdentificationChange::admit_for_test(files, bae_import_base::Admission::Automatic),
        )])
        .await
        .unwrap();
    assert!(tables.load_candidate_standing(key).await.unwrap().identification.is_some());
    let (ended, admitted, _) = tables.load_import_progress().await.unwrap();
    assert_eq!((ended, admitted), (0, 1));
}

/// The candidate at `key` stands with no identification, and the batch it
/// was counted in is over.
async fn assert_identification_ended(db: &Store, key: &bae_import_base::CandidateKey) {
    let tables = crate::ImportTables::new(db.clone());
    assert_eq!(
        tables.load_candidate_standing(key).await.unwrap().identification,
        None,
        "{key}'s identification ended with it"
    );
    let (ended, admitted, _) = tables.load_import_progress().await.unwrap();
    assert_eq!((ended, admitted), (0, 0));
}

/// The pane candidate's key and files, stored and admitted.
async fn admitted_pane_candidate(
    db: &Store,
) -> (bae_import_base::CandidateKey, bae_import_base::CandidateFiles) {
    let (_, hash) = stored_pane_candidate(db).await;
    let key = pane_candidate_key();
    let files = bae_import_base::CandidateFiles { content_hash: hash, file_edit_revision: 0 };
    admitted(db, &key, files.clone()).await;
    (key, files)
}

#[tokio::test]
async fn a_pass_that_no_longer_finds_a_candidate_ends_its_identification() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let tables = crate::ImportTables::new(db.clone());
    let (key, _) = admitted_pane_candidate(&db).await;
    let root = host_root("/music");

    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables.finish_folder_scan(&root, generation, None).await.unwrap();

    assert!(tables.load_folder_scan_item(&key).await.unwrap().is_none());
    assert_identification_ended(&db, &key).await;
}

#[tokio::test]
async fn an_entry_rewritten_with_other_files_ends_its_run() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let tables = crate::ImportTables::new(db.clone());
    let (key, _) = admitted_pane_candidate(&db).await;
    let root = host_root("/music");
    let run = bae_import_base::IdentifyRunId::for_test(1);
    tables.take_next_identification(run, Vec::new()).await.unwrap().expect("the candidate waits");
    tables
        .change_candidate_identifications(vec![(
            key.clone(),
            IdentificationChange::RunStarted { run },
        )])
        .await
        .unwrap();

    // The same files again keep it.
    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables
        .save_folder_scan_item(&root, generation, &pane_candidate_item(&root))
        .await
        .unwrap()
        .expect("the current scan accepts the candidate");
    assert!(tables.load_candidate_standing(&key).await.unwrap().identification.is_some());

    let mut reshaped = pane_candidate_item(&root);
    let bae_import_base::folder_scanner::ScanItem::Valid(candidate) = &mut reshaped else {
        unreachable!("the fixture creates a valid candidate")
    };
    candidate.files.files[0].file.version.size += 1;
    tables
        .save_folder_scan_item(&root, generation, &reshaped)
        .await
        .unwrap()
        .expect("the current scan accepts the candidate");

    assert_identification_ended(&db, &key).await;
}

/// A typed search is of the files it was started for: the scan writing the
/// candidate with the same files keeps it, and the write that reads it with
/// other files ends it, every row it owns with it.
#[tokio::test]
async fn an_entry_rewritten_with_other_files_ends_its_search() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let tables = crate::ImportTables::new(db.clone());
    stored_pane_candidate(&db).await;
    let key = pane_candidate_key();
    let root = host_root("/music");
    let (run, _) = tables
        .start_candidate_search(
            &key,
            &bae_catalogs::search::SearchQuery::Barcode { barcode: "012345678905".to_string() },
            &[bae_preferences::CatalogAvailability {
                catalog: bae_catalogs::catalog::LookupCatalog::Discogs,
                state: bae_preferences::SourceAvailability::On,
            }],
        )
        .await
        .unwrap();
    assert!(tables
        .land_candidate_search(
            run,
            bae_catalogs::catalog::LookupCatalog::Discogs,
            Ok(vec![bae_catalogs::search::MetadataResult::for_test(
                bae_catalogs::catalog::LookupCatalog::Discogs,
                "dg-1",
                None,
            )]),
        )
        .await
        .unwrap());
    let searched = |db: Store| async move {
        let tables = crate::ImportTables::new(db);
        tables.load_candidate_search_for_test(&pane_candidate_key()).await
    };
    assert!(searched(db.clone()).await.is_some());

    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables
        .save_folder_scan_item(&root, generation, &pane_candidate_item(&root))
        .await
        .unwrap()
        .expect("the current scan accepts the candidate");
    assert!(searched(db.clone()).await.is_some(), "the same files keep their search");

    let mut reshaped = pane_candidate_item(&root);
    let bae_import_base::folder_scanner::ScanItem::Valid(candidate) = &mut reshaped else {
        unreachable!("the fixture creates a valid candidate")
    };
    candidate.files.files[0].file.version.size += 1;
    tables
        .save_folder_scan_item(&root, generation, &reshaped)
        .await
        .unwrap()
        .expect("the current scan accepts the candidate");

    assert!(searched(db.clone()).await.is_none());
    assert_eq!(
        db.read(|sql| {
            Ok(bae_store::statement_row(
                &sql,
                &super::test_reads::MatchesFromParams { source: "discogs".to_string() },
            )?
            .held)
        })
        .await
        .unwrap(),
        0,
        "the releases it held went with it"
    );
}

#[tokio::test]
async fn a_file_decision_ends_its_candidate_s_identification() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let (files, hash) = stored_pane_candidate(&db).await;
    let key = pane_candidate_key();
    admitted(
        &db,
        &key,
        bae_import_base::CandidateFiles { content_hash: hash.clone(), file_edit_revision: 0 },
    )
    .await;
    let (metadata_revision, draft) = current_draft(&db, &hash).await;

    crate::ImportTables::new(db.clone())
        .store_file_decisions(
            &as_read(&hash, metadata_revision),
            &key,
            &CandidateFileEdits::default(),
            &[(key.clone(), files)],
            draft,
        )
        .await
        .unwrap();

    assert_identification_ended(&db, &key).await;
}

#[tokio::test]
async fn separating_a_picked_grouping_ends_its_release_s_identification() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let tables = crate::ImportTables::new(db.clone());
    let root = host_root("/music");
    tables.add_watched_import_folder(&root).await.unwrap();
    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    let mut members = Vec::new();
    for name in ["Volume A", "Volume B"] {
        let mut folder = candidate(&root, name);
        // A file of its own per folder, so no two share a path on disk.
        for entry in &mut folder.files.files {
            entry.file.version.path = folder.path.join(&entry.file.relative_path);
        }
        tables
            .save_folder_scan_item(
                &root,
                generation,
                &bae_import_base::folder_scanner::ScanItem::Valid(folder.clone()),
            )
            .await
            .unwrap()
            .expect("the scan generation is current");
        members.push(folder);
    }
    tables.finish_folder_scan(&root, generation, None).await.unwrap();
    let key = bae_import_base::CandidateKey::grouping("picked");
    tables.combine_releases(key.clone(), members, crate::FoundReleases::Leave).await.unwrap();
    let release = tables
        .load_release_candidate(&key)
        .await
        .unwrap()
        .unwrap()
        .expect("the grouping's release is stored");
    // A separation is refused while a run is queued or running, so this
    // identification is one that failed to start.
    tables
        .change_candidate_identifications(vec![(
            key.clone(),
            bae_import_base::candidate_standing::IdentificationChange::CheckFailed {
                files: bae_import_base::CandidateFiles::of(&release),
                failure: bae_import_base::SaveFailure::NotWritten { error: "no run".to_string() },
            },
        )])
        .await
        .unwrap();
    assert!(tables.load_candidate_standing(&key).await.unwrap().identification.is_some());

    tables.separate_picked_grouping(&key, crate::FoundReleases::Leave).await.unwrap();

    assert_identification_ended(&db, &key).await;
}

#[tokio::test]
async fn removing_a_watched_folder_ends_its_candidates_identification_and_keeps_an_import() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let tables = crate::ImportTables::new(db.clone());
    let (key, _) = admitted_pane_candidate(&db).await;
    tables.claim_candidate_import(&key, "import-1", None).await.unwrap();

    tables
        .remove_watched_import_folders(vec![host_root("/music")], None)
        .await
        .unwrap()
        .expect("the folder was watched");

    assert_identification_ended(&db, &key).await;
    assert!(
        tables.load_candidate_standing(&key).await.unwrap().import.is_some(),
        "the import outlives its candidate until its own ending"
    );
}
