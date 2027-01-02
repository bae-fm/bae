//! What a cancel, a step and an end do to the import that owns a candidate.

use super::*;
use bae_store::test_fixtures::empty_db;

/// `key` claimed for an import and moved to `step`.
async fn importing(tables: &ImportTables, key: &CandidateKey, import_id: &str, step: ImportStep) {
    let claim = tables.claim_candidate_import(key, import_id, None).await.unwrap();
    assert!(matches!(claim, ImportClaim::Claimed { .. }));
    tables.move_candidate_import(key, import_id, step).await.unwrap();
}

/// A cancel ends an import at `step`, and the import can take no step and store
/// no end of its own after that.
async fn assert_cancel_ends(step: ImportStep) {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let tables = ImportTables::new(db);
    let (key, id) = (CandidateKey::test_rooted("/music/Album"), "import");
    importing(&tables, &key, id, step).await;

    let cancelled = tables.cancel_candidate_import(&key).await.unwrap();

    assert_eq!(cancelled, ImportCancel::Cancelled { import_id: id.to_string() });
    let next = ImportStep::Running(ImportPhase::Finalizing);
    tables.move_candidate_import(&key, id, next).await.unwrap_err();
    assert!(!tables.end_candidate_import(&key, id).await.unwrap());
    let again = tables.cancel_candidate_import(&key).await.unwrap();
    assert_eq!(again, ImportCancel::NotImporting);
}

#[tokio::test]
async fn a_cancel_ends_an_import_waiting_for_the_worker() {
    assert_cancel_ends(ImportStep::Preparing(PrepareStep::Queued)).await;
}

#[tokio::test]
async fn a_cancel_ends_an_import_checking_its_files() {
    assert_cancel_ends(ImportStep::Preparing(PrepareStep::ValidatingSourceFiles)).await;
}

#[tokio::test]
async fn a_cancel_ends_an_import_reading_its_files() {
    assert_cancel_ends(ImportStep::Running(ImportPhase::ReadingFiles)).await;
}

#[tokio::test]
async fn a_cancel_ends_an_import_measuring_loudness() {
    assert_cancel_ends(ImportStep::Running(ImportPhase::MeasuringLoudness)).await;
}

/// An import that writes its release goes on, whoever cancels it.
#[tokio::test]
async fn a_cancel_leaves_an_import_that_writes_its_release() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let tables = ImportTables::new(db);
    let writing = CandidateKey::test_rooted("/music/Writing");
    let waiting = CandidateKey::test_rooted("/music/Waiting");
    let finalizing = ImportStep::Running(ImportPhase::Finalizing);
    importing(&tables, &writing, "writing", finalizing).await;
    importing(&tables, &waiting, "waiting", ImportStep::Preparing(PrepareStep::Queued)).await;

    assert_eq!(tables.cancel_candidate_import(&writing).await.unwrap(), ImportCancel::Writing);
    let cancelled = tables.cancel_every_import().await.unwrap();

    assert_eq!(cancelled, [(waiting, "waiting".to_string())]);
    assert!(tables.end_candidate_import(&writing, "writing").await.unwrap());
}
