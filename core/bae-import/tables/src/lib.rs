//! Import's own tables in the library's store: the folder scans, each
//! candidate's stored state, and the releases groupings make.
//! Their SQL is functions over coven's write and read contexts, so an import
//! commit runs them and db's row writers in one transaction; [`ImportTables`]
//! runs them through the store for everything else.

pub mod album_link_rows;
pub mod album_link_waits;
pub mod catalog_apply_steps;
pub mod cover_labels;
pub mod credit_resolutions;
pub mod downscaled_copies;
pub mod draft_layout;
pub mod draft_rows;
pub mod folder_scans;
pub mod import_origin;
pub mod import_state;
pub mod layout_bindings;
pub mod person_standings;
pub mod picture_copies;
pub mod preparations;
pub mod release_edit;
pub mod release_groupings;
pub mod release_sheet_decisions;
pub mod sheet_decision_columns;
pub mod skipped_candidates;
pub mod source_releases;
pub mod stored_credits;
pub mod trim;
pub mod watched_folders;

pub use folder_scans::DbCandidateFileTagSnapshot;
pub use folder_scans::{FinishedScan, ScanItemWrite};
pub use folder_scans::{
    FolderEntryToWrite, FolderReadAgain, FolderReadingCommit, FolderReadingStamp,
    FolderReadingWrite, ScanItemReadings, ScanItemSeed, ScanItemToWrite, StoredFolder,
    StoredReadings,
};
#[cfg(any(test, feature = "test-utils", debug_assertions))]
pub use import_state::DbCandidatePaneRows;
#[cfg(any(test, feature = "test-utils"))]
pub use import_state::ImportClaim;
pub use import_state::{
    AnswerPictures, DbCandidateIdentifyResult, DbImportCandidateState, ImportCommitError,
    NewImportCandidateVerdict, VerdictPick,
};
pub use import_state::{
    CancelledIdentification, CandidateBeingIdentified, FailedImportEnd, FoundReleases,
    IdentificationMoves, ImportCancel,
    NextIdentification, TakenIdentification,
};
pub use import_state::{
    CandidatePreparationRead, CandidateSaveExpectation, CandidateSaveExtras, CandidateSaved,
    CheckVerdictLanded, ImportCommitGuard, ImportExpectation, ImportPreparationRead, ImportRows,
    NewAlbum, PickCoverChange, PictureCheckChange, PictureCheckWrite, PreparedImportFile,
    RunVerdictLanded, RunVerdictSaved,
};
pub use import_state::{
    CoversToFetch, DamagedPickCover, EndedPickCover, PickCover, PickCoverEnd, PickCoverFetch,
    PickCoverFetched, PickCoverState, PickPicture, ReplacedPickFetch,
};
pub use import_state::{
    DamagedCheck, NextCheck, ScannedBefore, StartedCheck, StartedCheckNow, WaitingCheck,
};
pub use import_state::{EarlierState, OwedPick, PictureCheck};
pub use release_edit::{
    release_edit_form_on, release_edit_layout_on, release_save_inputs_unchanged_on,
    store_release_edit_sheet_decisions_on, EditorPartRead, ReleaseEditContext,
    ReleaseEditSeedRefusal, ReleaseSaveInputs,
};
pub use release_groupings::{entry::CandidateStanding, GroupingChanges};
pub use release_groupings::{CandidateEntry, GroupingFacts, ScannedEntry};
pub use watched_folders::WatchedFoldersRemoved;

include!(concat!(env!("OUT_DIR"), "/schema.rs"));

use bae_catalogs::catalog::Catalog;
use bae_records::*;
use bae_store::path_column;
use bae_store::query::*;
use bae_store::*;
use bae_store::{ReadContext, WriteContext};
use std::collections::HashMap;
use std::str::FromStr;

/// The carrier that `key`, the value stored in `what`, names; `None` where
/// nothing is stored.
pub fn medium_of(
    what: &str,
    key: Option<String>,
) -> Result<Option<bae_types::pressing::Medium>, DbError> {
    key.map(|key| {
        bae_types::pressing::Medium::from_key(&key).ok_or_else(|| DbError::unreadable(what, &key))
    })
    .transpose()
}

/// What a read fetched, still to be assembled — boxed so a read on either
/// connection hands back one type.
pub type FinishRead<T> = Box<dyn FnOnce() -> Result<T, DbError> + Send + 'static>;

/// `keys` as a JSON array of their bytes in hex, for a query that matches a
/// key column with `unhex(value)` over `json_each`.
pub fn key_hex_list<'a>(keys: impl Iterator<Item = &'a bae_import_base::CandidateKey>) -> String {
    serde_json::to_string(&keys.map(|key| hex::encode(key.as_bytes())).collect::<Vec<_>>())
        .expect("hex text serializes as JSON")
}

/// The schema this crate's tests open their stores on: the local cache's
/// part, records' and release storage's parts, people's and membership's,
/// preferences', playback's and import's.
#[cfg(any(test, feature = "test-utils"))]
pub static TEST_SCHEMA: &bae_store::Schema = {
    static SCHEMA: bae_store::Schema = bae_store::Schema::new(&[
        bae_store::SCHEMA_PARTS,
        bae_local_cache::SCHEMA_PARTS,
        bae_records::SCHEMA_PARTS,
        bae_members::SCHEMA_PARTS,
        bae_preferences::SCHEMA_PARTS,
        bae_playback::SCHEMA_PARTS,
        crate::SCHEMA_PARTS,
    ]);
    &SCHEMA
};

/// The library's store, as import reads and writes its own tables in it.
#[derive(Clone, Debug)]
pub struct ImportTables {
    pub(crate) store: Store,
}

impl ImportTables {
    pub fn new(store: Store) -> Self {
        Self { store }
    }
}

#[cfg(any(test, feature = "test-utils"))]
pub mod test_fixtures;
#[cfg(any(test, feature = "test-utils"))]
pub mod test_library;
#[cfg(any(test, feature = "test-utils"))]
pub mod test_searches;
#[cfg(any(test, feature = "test-utils"))]
pub mod test_verdicts;
#[cfg(any(test, feature = "test-utils"))]
#[path = "lib_tests.rs"]
pub mod tests;
