//! Revealing a candidate in the import list: the request that shows it and
//! where it sits there.

use crate::types::{BridgeImportListRequest, BridgeImportListReveal};
use bae_import::import_list::list_items::{order_name, ListBinding};
use bae_import::import_list::tab_of;
use bae_import::{
    CandidateKey, FolderReleaseDecisionKey, ImportListFolds, ImportListRequest, ImportListView,
    PendingFilter,
};
use bae_store::query::to_u64;
use bae_store::{path_column, statement_optional, DbError};

// Where the candidate at `opened` shows once revealed: its tab, its group,
// and how many items sit before it among its tab's, in the list's order with
// the filters cleared and its group opened.
coven::read!(
    Revealed(
        list_order: String, tab: Option<String>, filter: Option<String>,
        filter_text: Option<String>, folds_only: bool, folded: String,
        opened: Option<bae_import::CandidateKey>
    ) { group_folder: Option<bae_import::RelativeFolder>, position: i64 },
    r#"
    WITH listed(release_key, release_position) AS (
        SELECT shown.release_key, shown.release_position
        FROM @bae_import_list::list_items::ShownReleases(
            list_order: :list_order, tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS shown
    )
    SELECT revealed.placed_tab AS tab, revealed.placed_root AS watched_folder_path,
        revealed.placed_group AS group_folder, listed.release_position AS position
    FROM @bae_import_list::fragments::PlacedReleases AS revealed
    JOIN listed ON listed.release_key = revealed.placed_key
    WHERE revealed.placed_key = :opened AND revealed.placed_item = 'candidate'
"#
);

/// The statement revealing the candidate at `key` from the list `request`
/// shows, whose tab is the candidate's own and whose filters are cleared.
fn reveal_params(request: &ImportListRequest, key: &CandidateKey) -> RevealedParams {
    let ListBinding { folds_only, folded, .. } = ListBinding::of(request);
    RevealedParams {
        list_order: order_name(request.view.order),
        tab: None,
        filter: None,
        filter_text: None,
        folds_only,
        folded,
        opened: Some(key.clone()),
    }
}

/// What revealing the candidate at `key` from the list `request` shows: the
/// request on the tab its placement puts it on, the filters cleared, its
/// group opened and the list's order and other folds kept, and where it sits
/// there. `None` for a candidate no tab lists.
pub(crate) fn reveal(
    sql: &impl bae_store::ReadStatements,
    request: &ImportListRequest,
    key: &CandidateKey,
) -> Result<Option<BridgeImportListReveal>, DbError> {
    let Some(row) = statement_optional(sql, &reveal_params(request, key))? else {
        return Ok(None);
    };
    let mut revealed = ImportListRequest {
        view: ImportListView {
            tab: tab_of(&row.tab)?,
            search: None,
            pending_filter: PendingFilter::All,
            order: request.view.order,
        },
        folds: request.folds.clone(),
    };
    if let Some(folder) = row.group_folder {
        let group = FolderReleaseDecisionKey {
            watched_folder_path: path_column::decode(row.watched_folder_path)?,
            relative_folder: folder,
        };
        match &mut revealed.folds {
            ImportListFolds::Only(folded) => {
                folded.remove(&group);
            }
            ImportListFolds::AllBut(open) => {
                open.insert(group);
            }
        }
    }
    Ok(Some(BridgeImportListReveal {
        request: BridgeImportListRequest::from_core(revealed),
        position: to_u64(row.position, "a revealed candidate's position")?,
    }))
}

#[cfg(test)]
#[path = "reveal_tests.rs"]
mod tests;
