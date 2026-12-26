//! The import tab's list, read from its placement.
//!
//! Every release's tab, Found state, group, dates, shown text and command
//! basis are in `import_list_placement`, which triggers keep in the write that
//! changes any table they come from. The surface keeps the list's view and
//! the groups it folds, and each read takes them as its request
//! (`ImportListRequest`), so no table stores them. A surface runs a live
//! query (`read`) for each window (a range of the list's order, whose rows
//! `window` reads by key), for the count and summary (`summary`), and for
//! what the selected rows hold and offer (`selection`); the surface keeps the
//! selection itself. `list_items` gives the list's items in its order to the
//! jump, the position and the actions on the list. A search reads the rows
//! its index (`import_list_search`) finds. SQLite places, filters, sorts and
//! counts every row; no Rust code does. Each read is one compiled statement,
//! except a window from a key, which counts the items before the key with a
//! second on the same snapshot.
//! The pane reads one candidate (`pane`) from the same placement.
//!
//! Its schema is the SQL files beside this one, a file per family of rules:
//! the placement and the rules it is kept by (`placement`), Found's groups
//! (`groups`), the counts (`counts`), the search index (`search`), the
//! triggers that place a release again when a table it is kept from changes
//! (`follows_scans`, `follows_groupings`, `follows_candidates`,
//! `follows_library`).

pub mod actions;
pub mod fragments;
pub mod pane_read;
pub mod part_fragments;
pub mod row_columns;
pub mod row_fragments;
pub mod top_reads;
pub mod window_reads;
use bae_import_tables::person_standings::artist_field_of_json;
pub mod candidate_detail;
pub mod counts;
pub mod follows_candidates;
pub mod follows_groupings;
pub mod follows_library;
pub mod follows_scans;
pub mod groups;
pub mod identifying;
pub mod list;
pub mod list_items;
pub mod listed;
pub mod mapping_rows;
#[cfg(feature = "test-utils")]
pub mod measurements;
pub mod pane;
pub mod placement;
pub mod read;
#[cfg(any(test, feature = "test-utils"))]
pub mod resumed;
pub mod search;
pub mod selected_reads;
pub mod selection;
pub mod summary;
#[cfg(any(test, feature = "test-utils"))]
pub mod test_reads;
pub mod window;

use bae_import_base::TriageTab;
use bae_import_tables::{folder_scans, import_state, release_groupings};
use bae_store::path_column;
use bae_store::query::*;
use bae_store::*;

include!(concat!(env!("OUT_DIR"), "/schema.rs"));

/// The schema the tests of the import list, and of the crates above it, open
/// their stores on: the tables' schema and the list's part.
#[cfg(any(test, feature = "test-utils"))]
pub static TEST_SCHEMA: &bae_store::Schema = {
    static SCHEMA: bae_store::Schema = bae_store::Schema::new(&[
        bae_store::SCHEMA_PARTS,
        bae_local_cache::SCHEMA_PARTS,
        bae_records::SCHEMA_PARTS,
        bae_members::SCHEMA_PARTS,
        bae_preferences::SCHEMA_PARTS,
        bae_playback::SCHEMA_PARTS,
        bae_import_tables::SCHEMA_PARTS,
        crate::SCHEMA_PARTS,
    ]);
    &SCHEMA
};

#[cfg(any(test, feature = "test-utils"))]
pub use candidate_detail::CandidateDraftPane;
#[cfg(any(test, feature = "test-utils"))]
pub use candidate_detail::ImportCandidateDetail;
pub use candidate_detail::ListedRelease;
pub use candidate_detail::{
    CandidateDraftSummary, CandidateImportStatus, CandidatePanePlacement, CandidateStage,
    ImportCandidateHead, LeftOutAudio,
};
#[cfg(any(test, feature = "test-utils"))]
pub use list::{FollowedImportList, ImportListRead, ImportQueueSummary};
pub use list::{
    ImportGroupHeader, ImportGroupMember, ImportListCount, ImportListFolds, ImportListItem,
    ImportListOrder, ImportListRequest, ImportListView, ImportWindow, NarrowedCount, PendingFilter,
    PendingFilterEntry, SearchText,
};

/// The library's store, as the import list reads and writes its own tables in
/// it.
#[derive(Clone, Debug)]
pub struct ImportList {
    store: Store,
}

impl ImportList {
    pub fn new(store: Store) -> Self {
        Self { store }
    }
}

/// The row of the folder at `key`, under the watched folder whose stored path
/// is `watched_folder_path`, that failed validation, from the `ListedRow`
/// document `document` that [`row_fragments::ListedRow`] states of its
/// placement.
pub fn invalid_row_of_document(
    watched_folder_path: Vec<u8>,
    key: bae_import_base::CandidateKey,
    document: &str,
) -> Result<bae_import_base::triage::InvalidRow, DbError> {
    window::invalid_row_of(watched_folder_path, key, row_columns::release_columns(document)?)
}

fn pending_filter_column(filter: PendingFilter) -> &'static str {
    match filter {
        PendingFilter::All => "all",
        PendingFilter::NeedsYou => "needs_you",
        PendingFilter::InProgress => "in_progress",
        PendingFilter::Identified => "identified",
        PendingFilter::Unmatched => "unmatched",
        PendingFilter::NotLookedUp => "not_looked_up",
    }
}

fn pending_filter_of(column: &str) -> Result<PendingFilter, DbError> {
    match column {
        "all" => Ok(PendingFilter::All),
        "needs_you" => Ok(PendingFilter::NeedsYou),
        "in_progress" => Ok(PendingFilter::InProgress),
        "identified" => Ok(PendingFilter::Identified),
        "unmatched" => Ok(PendingFilter::Unmatched),
        "not_looked_up" => Ok(PendingFilter::NotLookedUp),
        other => Err(DbError::unreadable("an import list's stored pending filter", other)),
    }
}

/// The tab as the placement's `tab` column holds it.
fn tab_column(tab: TriageTab) -> &'static str {
    match tab {
        TriageTab::Pending => "pending",
        TriageTab::Done => "done",
        TriageTab::Skipped => "skipped",
    }
}

pub fn tab_of(column: &str) -> Result<TriageTab, DbError> {
    match column {
        "pending" => Ok(TriageTab::Pending),
        "done" => Ok(TriageTab::Done),
        "skipped" => Ok(TriageTab::Skipped),
        other => Err(DbError::unreadable("a placement's stored tab", other)),
    }
}

#[cfg(any(test, feature = "test-utils"))]
#[path = "lib_tests.rs"]
pub mod tests;

#[cfg(test)]
#[path = "found_dates_tests.rs"]
mod found_dates_tests;

#[cfg(test)]
#[path = "person_standings_tests.rs"]
mod person_standings_tests;
