//! Helpers the tests of this module, and the tests of the crates above it, share.

use super::*;
use crate::import_state::tests::{pane_candidate_key, stored_pane_candidate};
use crate::test_fixtures::signals_context;
use bae_catalogs::catalog::LookupCatalog;
use bae_import_base::Admission;
use bae_store::test_fixtures::empty_db;

/// Tables over a library whose scan holds one folder candidate, its key and
/// the files it is identified as.
pub async fn scanned(
) -> (ImportTables, CandidateKey, CandidateFiles, bae_util::test_files::TestFolder) {
    let (db, tmp) = empty_db(crate::TEST_SCHEMA).await;
    let (_, content_hash) = stored_pane_candidate(&db).await;
    let files = CandidateFiles { content_hash, file_edit_revision: 0 };
    (ImportTables::new(db), pane_candidate_key(), files, tmp)
}

/// Tables over an empty library.
pub async fn library() -> (ImportTables, bae_util::test_files::TestFolder) {
    let (db, tmp) = empty_db(crate::TEST_SCHEMA).await;
    (ImportTables::new(db), tmp)
}

pub async fn change(tables: &ImportTables, key: &CandidateKey, change: IdentificationChange) {
    tables.change_candidate_identifications(vec![(key.clone(), change)]).await.unwrap();
}

pub async fn admit(
    tables: &ImportTables,
    key: &CandidateKey,
    files: &CandidateFiles,
    admission: Admission,
) {
    change(tables, key, IdentificationChange::admit_for_test(files.clone(), admission)).await;
}

/// Start `run` of `key` with `state`, and where `state` is its answer, move
/// the standing to it being written, as the identify driver reports.
pub async fn report(
    tables: &ImportTables,
    key: &CandidateKey,
    files: &CandidateFiles,
    run: IdentifyRunId,
    state: IdentifyState,
) {
    change(tables, key, IdentificationChange::Taken { run }).await;
    tables.start_candidate_run(key, files, run, &state).await.unwrap();
    if state.is_terminal() {
        let reads_pick = state.picks_unattended();
        change(tables, key, IdentificationChange::RunAnswered { run, reads_pick }).await;
    }
}

/// A run partway through: its disc ID and ISRCs still being read, the
/// artwork still being scanned, and its one barcode answered by one catalog
/// with a release while the other is still looking.
pub fn barcode_half_answered() -> bae_identify::IdentifyState {
    use bae_identify::{LookupState, ProviderLookup, ValueLookup};

    let mut context = signals_context(9);
    context.providers = vec![LookupCatalog::MusicBrainz, LookupCatalog::Discogs];
    context.artwork = bae_identify::signals::ArtworkScan::Reading {
        current: Some("back.jpg".to_string()),
        position: 1,
        total: 2,
    };
    context.barcode.codes = vec![bae_identify::signals::SourcedValue::in_file(
        "0123456789012".to_string(),
        "back.jpg".to_string(),
    )];
    context.barcode.had_source = true;
    bae_identify::IdentifyState::Triangulating {
        discid: bae_identify::DiscidProgress::Computing,
        barcode: bae_identify::BarcodeProgress::Lookups {
            codes: vec![ValueLookup {
                value: "0123456789012".to_string(),
                providers: vec![
                    ProviderLookup {
                        source: LookupCatalog::MusicBrainz,
                        state: LookupState::Done {
                            results: vec![bae_catalogs::search::MetadataResult::for_test(
                                LookupCatalog::MusicBrainz,
                                "mb-release",
                                Some("mb-group"),
                            )],
                        },
                    },
                    ProviderLookup {
                        source: LookupCatalog::Discogs,
                        state: LookupState::LookingUp,
                    },
                ],
            }],
        },
        catalog: bae_identify::CatalogProgress::Skipped,
        isrc: bae_identify::IsrcProgress::Reading,
        search: bae_identify::SearchProgress::Pending,
        context,
    }
}
