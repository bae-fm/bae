//! What the pane resumes of a candidate: the identify state its stored
//! verdict stands back up as, beside the run in flight.

use super::*;
use bae_import_base::candidate_standing::CandidateFiles;
use bae_import_base::test_fixtures::{extracted_signals, run};
use bae_import_base::Admission;
use bae_import_tables::import_state::run_rows::support::{admit, barcode_half_answered, report};
use bae_import_tables::import_state::tests::{pane_candidate_key, stored_pane_candidate};
use bae_import_tables::ImportTables;
use bae_import_tables::{AnswerPictures, NewImportCandidateVerdict};
use bae_store::test_fixtures::empty_db;

/// A candidate that holds a stored verdict and a run in flight reads the
/// cards of each apart: the statement returns one row for each pressing row
/// of both, in owner order.
#[tokio::test]
async fn a_candidate_reads_the_cards_of_its_verdict_and_of_its_run_apart() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let (_, content_hash) = stored_pane_candidate(&db).await;
    let files = CandidateFiles { content_hash, file_edit_revision: 0 };
    let key = &pane_candidate_key();
    let tables = ImportTables::new(db.clone());
    let import_list = ImportList::new(db);
    assert!(tables
        .store_verdict(
            &NewImportCandidateVerdict {
                content_hash: files.content_hash.clone(),
                file_edit_revision: files.file_edit_revision,
                candidate_key: key.clone(),
                verdict: bae_import_tables::test_library::verdict("stored-release", None),
                signals: extracted_signals(),
                pick: None,
                releases: Vec::new(),
                pictures: AnswerPictures::Read,
            },
            &coven::UuidIds
        )
        .await
        .unwrap());
    admit(&tables, key, &files, Admission::Requested).await;
    report(&tables, key, &files, run(1), barcode_half_answered()).await;

    let (resumed_identify_state, _evidence) =
        import_list.load_resumed_candidate(key).await.unwrap();
    let runtime = bae_import_base::candidate_standing::compose(
        key,
        &tables.load_candidate_runtime(key).await.unwrap(),
    );

    let leads = |groups: &[bae_identify::release_group::ReleaseGroup]| -> Vec<String> {
        groups
            .iter()
            .flat_map(|group| group.pressings().map(|row| row.lead().release_id.clone()))
            .collect()
    };
    let bae_identify::IdentifyStateView::Found { cards, .. } = &resumed_identify_state else {
        panic!("the stored verdict is a found one");
    };
    assert_eq!(leads(&cards.groups), ["stored-release"]);
    let Some(bae_import_base::IdentificationInFlight::Run(published)) = runtime
        .as_ref()
        .and_then(bae_import_base::CandidateRuntimeSnapshot::identification_in_flight)
    else {
        panic!("the run is in flight");
    };
    assert_eq!(leads(&published.cards.cards.groups), ["mb-release"]);
}
