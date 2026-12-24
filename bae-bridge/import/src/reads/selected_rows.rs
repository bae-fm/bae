//! The rows the person selected that the import list shows: what a bulk
//! action runs over.

use super::shown_releases::shown_params;
use crate::app_services::{SelectedCandidate, SelectedRows};
use bae_import::import_list::list_items::Item;
use bae_import::import_list::selected_reads::action_flag;
use bae_import::{CandidateAction, CandidateKey, ImportListRequest};
use bae_store::{statement_rows, DbError};

// The releases among `keys`, a JSON array of their keys in hex, that the list
// shows, in its order, each with its item and its folder's name; and, when
// `acting` names a command's flag, only those that offer the command.
coven::read!(
    Selected(
        list_order: String, tab: Option<String>, filter: Option<String>,
        filter_text: Option<String>, folds_only: bool, folded: String,
        opened: Option<bae_import::CandidateKey>, keys: String, acting: Option<String>
    ) { name: Option<String> },
    r#"
    WITH listed(release_key, release_position) AS (
        SELECT shown.release_key, shown.release_position
        FROM @bae_import_list::list_items::ShownReleases(
            list_order: :list_order, tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS shown
    ), named(root, key, name) AS (
        SELECT scan.listed_root, scan.listed_key, scan.listed_name
        FROM @bae_import_tables::folder_scans::listed_fragments::ListedScan AS scan
    )
    SELECT p.placed_item AS item, p.placed_key AS key, named.name
    FROM json_each(:keys) AS asked
    JOIN listed ON listed.release_key = unhex(asked.value)
    JOIN @bae_import_list::fragments::PlacedReleases AS p ON p.placed_key = listed.release_key
    JOIN named ON named.root = p.placed_root AND named.key = p.placed_key
    WHERE :acting IS NULL
       OR (p.placed_item = 'candidate'
           AND json_extract(p.placed_actions, '$.' || :acting) = 1)
    ORDER BY listed.release_position
"#
);

/// The rows at `keys` the list `request` shows, in its order, and, when the
/// caller names a command in `acting`, only the rows that offer it.
pub(crate) fn selected(
    sql: &impl bae_store::ReadStatements,
    request: &ImportListRequest,
    keys: &[CandidateKey],
    acting: Option<CandidateAction>,
) -> Result<SelectedRows, DbError> {
    // Combining acts on every selected row, whatever each offers.
    let acting = match acting {
        Some(CandidateAction::Combine) | None => None,
        Some(action) => Some(action_flag(action)),
    };
    let params = shown_params!(
        SelectedParams,
        request,
        keys: bae_import::tables::key_hex_list(keys.iter()),
        acting: acting
    );
    let mut selected = SelectedRows::default();
    for row in statement_rows(sql, &params)? {
        match Item::of(&row.item)? {
            Item::Candidate => {
                let name = row.name.ok_or_else(|| {
                    DbError::unreadable("a selected release's name", None::<String>)
                })?;
                selected.candidates.push(SelectedCandidate { candidate_key: row.key.into(), name });
            }
            Item::Invalid | Item::Group => selected.invalid.push(row.key.into()),
        }
    }
    Ok(selected)
}

#[cfg(test)]
#[path = "selected_rows_tests.rs"]
mod tests;
