//! What a cancel, a step and an end do to the import that owns a candidate.

use super::*;
use bae_store::test_fixtures::empty_db;

/// `key` claimed for an import and moved to `step`.
async fn importing(tables: &ImportTables, key: &CandidateKey, import_id: &str, step: ImportStep) {
    let claim = tables.claim_candidate_import(key, import_id, None).await.unwrap();
    assert!(matches!(claim, ImportClaim::Claimed { .. }));
    tables.move_candidate_import(key, import_id, step).await.unwrap();
}

/// A cancel ends an import at each step before the one that writes its release,
/// and the import can take no step and store no end of its own after that.
#[tokio::test]
async fn a_cancel_ends_an_import_up_to_the_write_of_its_release() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let tables = ImportTables::new(db);
    let steps = [
        ImportStep::Preparing(PrepareStep::Queued),
        ImportStep::Preparing(PrepareStep::ValidatingSourceFiles),
        ImportStep::Running(ImportPhase::ReadingFiles),
        ImportStep::Running(ImportPhase::MeasuringLoudness),
    ];
    for (number, step) in steps.into_iter().enumerate() {
        let key = CandidateKey::test_rooted(&format!("/music/{number}"));
        let id = format!("import-{number}");
        importing(&tables, &key, &id, step).await;

        let cancelled = tables.cancel_candidate_import(&key).await.unwrap();

        assert_eq!(cancelled, ImportCancel::Cancelled { import_id: id.clone() });
        let next = ImportStep::Running(ImportPhase::Finalizing);
        tables.move_candidate_import(&key, &id, next).await.unwrap_err();
        assert!(!tables.end_candidate_import(&key, &id).await.unwrap());
        let again = tables.cancel_candidate_import(&key).await.unwrap();
        assert_eq!(again, ImportCancel::NotImporting);
    }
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
