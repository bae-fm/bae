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
//! counts every row; no Rust code does. Each read is one compiled statement.
//! The pane reads one candidate (`pane`) from the same placement.
//!
//! Its schema is the SQL files beside this one, a file per family of rules:
//! the placement and the rules it is kept by (`placement`), Found's groups
//! (`groups`), the counts (`counts`), the search index (`search`), the
//! triggers that place a release again when a table it is kept from changes
//! (`follows_scans`, `follows_groupings`, `follows_candidates`,
//! `follows_library`).

mod actions;
pub(crate) mod fragments;
pub mod pane_read;
pub(crate) mod part_fragments;
mod person_standings;
mod row_columns;
pub(crate) mod row_fragments;
mod top_reads;
mod window_reads;
pub(crate) use person_standings::artist_field_of_json;
mod counts;
mod follows_candidates;
mod follows_groupings;
mod follows_library;
mod follows_scans;
mod groups;
pub(crate) mod list_items;
mod listed;
pub mod mapping_rows;
pub mod pane;
pub mod placement;
mod read;
#[cfg(any(test, feature = "test-utils"))]
mod resumed;
mod search;
mod selection;
pub(crate) mod summary;
#[cfg(any(test, feature = "test-utils"))]
pub(crate) mod test_reads;
mod window;

use super::*;
use crate::list::{ImportListFolds, ImportListRequest};
use crate::{PendingFilter, TriageTab};
use bae_store::{statement_optional, statement_row, statement_rows};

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
    key: crate::CandidateKey,
    document: &str,
) -> Result<crate::triage::InvalidRow, DbError> {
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

fn tab_of(column: &str) -> Result<TriageTab, DbError> {
    match column {
        "pending" => Ok(TriageTab::Pending),
        "done" => Ok(TriageTab::Done),
        "skipped" => Ok(TriageTab::Skipped),
        other => Err(DbError::unreadable("a placement's stored tab", other)),
    }
}

#[cfg(test)]
#[path = "import_list_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "import_list/found_dates_tests.rs"]
mod found_dates_tests;
