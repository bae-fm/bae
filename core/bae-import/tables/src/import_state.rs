//! Each import candidate's stored state, by the content hash of its files:
//! its state row and what hangs off it — the draft, the file decisions, the
//! verdict and its ledger, the matches, searches and lookups, the session,
//! the standing and the import that commits it. Their tables are the SQL
//! files beside the row files.

use super::*;
use bae_import_base::candidate_standing::{
    CandidateMoved, CandidateStateRefusal, ImportCommitRefusal, PreparationRefusal,
};

pub mod album_pick_rows;
pub mod blank_draft_rows;
pub mod candidate_rows;
pub mod card_fragments;
pub mod cards_fragment;
pub mod cards_read;
pub mod check_queue_rows;
pub mod claim_rows;
pub mod cover_fetch;
pub mod cover_rows;
pub mod current_owner;
pub mod draft_store;
pub mod draft_values;
pub mod failure_rows;
pub mod file_decision_rows;
pub mod fragments;
pub mod identify_state_rows;
pub mod import_claim_rows;
pub mod import_commit;
pub mod layout;
pub mod ledger_rows;
pub mod listed_fragments;
pub mod lookup_choice_rows;
pub mod lookup_failure_columns;
pub mod match_record;
pub mod match_rows;
pub mod pane_failure_rows;
pub mod pane_rows;
pub mod pick_cover_rows;
pub mod picture_check_rows;
pub mod preparation_rows;
pub mod queue_rows;
pub mod release_link_rows;
pub mod row_fragments;
pub mod rows;
pub mod run_rows;
pub mod search_reads;
pub mod search_rows;
pub mod seed_rows;
pub mod shared_album_rows;
pub mod signal_rows;
pub mod standing_rows;
pub mod state_fragments;
#[cfg(any(test, feature = "test-utils"))]
pub mod test_reads;
pub mod verdict_failure_rows;
pub mod verdict_layout;
pub mod verdict_rows;

pub(super) use candidate_rows::CandidateRows;
pub use cards_read::{first_with_cards, key_verdicts_of, runs_by_key, KeyVerdicts};
pub use check_queue_rows::{
    DamagedCheck, NextCheck, ScannedBefore, StartedCheck, StartedCheckNow, WaitingCheck,
};
pub use claim_rows::{
    claimed_records_of_json, store_claims_of_albums_on, store_claims_of_releases_on,
};
pub use cover_rows::StoredCover;
use failure_rows::delete_failure_on;
#[cfg(any(test, feature = "test-utils", debug_assertions))]
use failure_rows::load_failure_on;
pub use failure_rows::{error_of, failure_of, FailedImportEnd};
pub(super) use file_decision_rows::load_candidate_file_edits_on;
use file_decision_rows::{delete_file_edits, insert_file_edits, settle_scanned_candidates};
use import_claim_rows::move_import_on;
pub use import_claim_rows::ImportCancel;
#[cfg(any(test, feature = "test-utils"))]
pub use import_claim_rows::ImportClaim;
pub use import_commit::ImportCommitError;
pub use import_commit::{
    ImportCommitGuard, ImportExpectation, ImportRows, NewAlbum, PreparedImportFile,
};
#[cfg(any(test, feature = "test-utils", debug_assertions))]
use pane_failure_rows::load_pane_failure_on;
pub use pane_failure_rows::pane_failure_of;
pub use pane_rows::draft_of;
#[cfg(any(test, feature = "test-utils", debug_assertions))]
pub use pane_rows::DbCandidatePaneRows;
pub use pane_rows::StoredProvenance;
pub use pane_rows::StoredTrack;
pub(crate) use pick_cover_rows::delete_pick_cover_of_candidate;
pub use pick_cover_rows::{
    CoversToFetch, DamagedPickCover, EndedPickCover, PickCover, PickCoverEnd, PickCoverFetch,
    PickCoverFetched, PickCoverState, PickPicture, ReplacedPickFetch,
};
pub(crate) use picture_check_rows::delete_picture_check_of_candidate_on;
pub use picture_check_rows::{EarlierState, OwedPick, PictureCheck};
pub use preparation_rows::{
    CandidatePreparationRead, CandidateSaveExpectation, CandidateSaveExtras, CandidateSaved,
    CheckVerdictLanded, ImportPreparationRead, PickCoverChange, PictureCheckChange,
    PictureCheckWrite, RunVerdictLanded, RunVerdictSaved,
};
pub(crate) use queue_rows::{admit_found_on, follow_scan_on};
pub use queue_rows::{
    end_file_work_unless_of_on, CancelledIdentification, CandidateBeingIdentified, FoundReleases,
    NextIdentification, TakenIdentification,
};
pub use release_link_rows::StoredReleaseLink;
pub use rows::current_state_of;
pub use rows::stored_verdict_view;
pub use rows::DbImportCandidateState;
pub(super) use seed_rows::{ensure_candidate_state, forget_at_or_below, restart_state_on};
pub use signal_rows::file_evidence_of_json;
use signal_rows::{delete_signals, store_candidate_signals};
#[cfg(any(test, feature = "test-utils"))]
pub use standing_rows::plant_facts_on;
#[cfg(any(test, feature = "test-utils"))]
pub use standing_rows::StandingColumn;
pub use standing_rows::{load_standing_on, standing_of};
pub use verdict_rows::folder_check_of;
pub use verdict_rows::{
    AnswerPictures, DbCandidateIdentifyResult, NewImportCandidateVerdict, VerdictPick,
};
// The source releases' tests store a run's releases as a release run does.
#[cfg(test)]
pub(super) use run_rows::store_release_run_on;
pub use standing_rows::{change_identification_on, IdentificationMoves, RuntimeFactColumns};

use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::records::LookupRef;
use bae_import_base::CandidateKey;
use rows::load_states_rows_on;
use standing_rows::end_identification_of_files_on;
use std::str::FromStr;
use verdict_rows::{delete_verdict, store_verdict};

impl ImportTables {
    /// Every stored `import_candidate_state` row, keyed by `content_hash`, for
    /// the tests that read back everything a write stored. A column holding a
    /// value no writer produces fails the read.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn load_import_candidate_states(
        &self,
    ) -> Result<HashMap<String, DbImportCandidateState>, DbError> {
        self.store
            .read(move |sql| load_states_rows_on(&sql, CandidateRows::All))
            .process(|process| process())
            .await
    }

    /// [`Self::load_import_candidate_states`], live: a test waits on the write
    /// it is after instead of reading again until it shows.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn subscribe_import_candidate_states(
        &self,
    ) -> coven::LiveQuery<HashMap<String, DbImportCandidateState>, bae_store::DbError> {
        self.store.subscribe(rows::EveryStateParams {}).process(rows::every_state_of)
    }

    pub async fn load_import_candidate_state(
        &self,
        content_hash: &str,
    ) -> Result<Option<DbImportCandidateState>, DbError> {
        let content_hash = content_hash.to_string();
        self.store
            .read(move |sql| {
                Ok((load_states_rows_on(&sql, CandidateRows::One(&content_hash))?, content_hash))
            })
            .process(|(process, content_hash)| Ok(process()?.remove(&content_hash)))
            .await
    }
}

/// A stored release a pick names; a catalog bae does not fetch from names
/// none.
fn lookup_reference(catalog: String, key: String) -> Result<LookupRef, DbError> {
    Ok(LookupRef::new(
        LookupCatalog::from_str(&catalog)
            .map_err(|_unknown| DbError::unreadable("a stored pick's catalog", &catalog))?,
        key,
    ))
}

#[cfg(any(test, feature = "test-utils"))]
#[path = "import_state_tests.rs"]
pub mod tests;

/// A column that the presence of its group of columns guarantees. Its absence
/// is a row the table's checks let through, which is refused as broken.
fn required<T>(value: Option<T>, column: &str) -> Result<T, DbError> {
    value.ok_or_else(|| {
        DbError::unreadable(
            format!("the {column} column of a candidate's stored rows"),
            None::<String>,
        )
    })
}
