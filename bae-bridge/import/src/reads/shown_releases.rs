//! The releases the import list shows: every one's key, which Select All
//! takes; the run between two, which a Shift-click takes; and where one sits.

use bae_import::{CandidateKey, ImportListRequest};
use bae_store::query::to_u64;
use bae_store::{statement_optional, statement_rows, DbError};

/// The parameters of a statement over the releases the list `request` shows:
/// those `ShownReleases` binds, and `rest`.
macro_rules! shown_params {
    ($params:ident, $request:expr $(, $field:ident : $value:expr)*) => {{
        let request: &bae_import::ImportListRequest = $request;
        let bae_import::import_list::list_items::ListBinding {
            tab,
            filter,
            filter_text,
            folds_only,
            folded,
        } = bae_import::import_list::list_items::ListBinding::of(request);
        $params {
            list_order: bae_import::import_list::list_items::order_name(request.view.order),
            tab: Some(tab),
            filter,
            filter_text,
            folds_only,
            folded,
            opened: None,
            $($field: $value,)*
        }
    }};
}
pub(super) use shown_params;

// Every release the list shows, in its order.
coven::read!(
    ShownKeys(
        list_order: String,
        tab: Option<String>,
        filter: Option<String>,
        filter_text: Option<String>,
        folds_only: bool,
        folded: String,
        opened: Option<bae_import::CandidateKey>,
    ),
    r#"
    WITH listed(release_key, release_position) AS (
        SELECT shown.release_key, shown.release_position
        FROM @bae_import_list::list_items::ShownReleases(
            list_order: :list_order, tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS shown
    )
    SELECT listed.release_key AS key
    FROM listed
    ORDER BY listed.release_position
"#
);

// The releases the list shows from the release `first` to the release
// `last`, both included, in the list's order: those whose places are between
// the two ends' places, which are one place when the list shows one end alone.
coven::read!(
    KeysBetween(
        list_order: String,
        tab: Option<String>,
        filter: Option<String>,
        filter_text: Option<String>,
        folds_only: bool,
        folded: String,
        opened: Option<bae_import::CandidateKey>,
        first: bae_import::CandidateKey,
        last: bae_import::CandidateKey,
    ),
    r#"
    WITH listed(release_key, release_position) AS (
        SELECT shown.release_key, shown.release_position
        FROM @bae_import_list::list_items::ShownReleases(
            list_order: :list_order, tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS shown
    ), ends(low, high) AS (
        SELECT MIN(listed.release_position), MAX(listed.release_position)
        FROM listed
        WHERE listed.release_key IN (:first, :last)
    )
    SELECT listed.release_key AS key
    FROM listed
    CROSS JOIN ends
    WHERE listed.release_position BETWEEN ends.low AND ends.high
    ORDER BY listed.release_position
"#
);

// Where the release at `key` sits in the list's order; no row when the list
// does not show it.
coven::read!(
    ShownPosition(
        list_order: String, tab: Option<String>, filter: Option<String>,
        filter_text: Option<String>, folds_only: bool, folded: String,
        opened: Option<bae_import::CandidateKey>, key: bae_import::CandidateKey
    ) { position: i64 },
    r#"
    WITH listed(release_key, release_position) AS (
        SELECT shown.release_key, shown.release_position
        FROM @bae_import_list::list_items::ShownReleases(
            list_order: :list_order, tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS shown
    )
    SELECT listed.release_position AS position
    FROM listed
    WHERE listed.release_key = :key
"#
);

/// Every release the list `request` shows, loaded by a surface or not.
pub(crate) fn shown_keys(
    sql: &impl bae_store::ReadStatements,
    request: &ImportListRequest,
) -> Result<Vec<CandidateKey>, DbError> {
    let params = shown_params!(ShownKeysParams, request);
    Ok(statement_rows(sql, &params)?.into_iter().map(|row| row.key.into()).collect())
}

/// The releases the list `request` shows from the release `from` to the
/// release `to`.
pub(crate) fn keys_between(
    sql: &impl bae_store::ReadStatements,
    request: &ImportListRequest,
    from: &CandidateKey,
    to: &CandidateKey,
) -> Result<Vec<CandidateKey>, DbError> {
    let params = shown_params!(KeysBetweenParams, request, first: from.clone(), last: to.clone());
    Ok(statement_rows(sql, &params)?.into_iter().map(|row| row.key.into()).collect())
}

/// Where the release at `key` sits in the list `request` shows; `None` when
/// the list does not show it.
pub(crate) fn position_of(
    sql: &impl bae_store::ReadStatements,
    request: &ImportListRequest,
    key: &CandidateKey,
) -> Result<Option<u64>, DbError> {
    let params = shown_params!(ShownPositionParams, request, key: key.clone());
    statement_optional(sql, &params)?
        .map(|row| to_u64(row.position, "an import list position"))
        .transpose()
}

#[cfg(test)]
#[path = "shown_releases_tests.rs"]
mod tests;
