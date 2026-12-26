//! The releases the import list shows: every one's key, which Select All
//! takes; the run between two, which a Shift-click takes; the one typed text
//! names; and where one sits.

use crate::types::BridgeImportListRelease;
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

// The first release the list shows whose shown title, or folder name where the
// row shows that, starts with `typed`, ignoring case, searched down from the
// first listed release of `keys`, a JSON array of keys as hex, or from below
// that release unless `keeps_selected`. The search goes back to the top after
// the last release, and starts at the top when the list shows none of `keys`.
coven::read!(
    ShownTyped(
        list_order: String, tab: Option<String>, filter: Option<String>,
        filter_text: Option<String>, folds_only: bool, folded: String,
        opened: Option<bae_import::CandidateKey>, keys: String, typed: String,
        keeps_selected: bool
    ) { position: i64, key: bae_import::CandidateKey },
    r#"
    WITH listed(release_key, release_position) AS MATERIALIZED (
        SELECT shown.release_key, shown.release_position
        FROM @bae_import_list::list_items::ShownReleases(
            list_order: :list_order, tab: :tab, filter: :filter, filter_text: :filter_text,
            folds_only: :folds_only, folded: :folded, opened: :opened) AS shown
    ), start(position) AS (
        SELECT MIN(listed.release_position) + iif(:keeps_selected, 0, 1)
        FROM json_each(:keys) AS asked
        JOIN listed ON listed.release_key = unhex(asked.value)
    )
    SELECT listed.release_position AS position, listed.release_key AS key
    FROM listed
    CROSS JOIN start
    JOIN @bae_import_list::fragments::PlacedReleases AS p ON p.placed_key = listed.release_key
    WHERE substr(p.placed_filter_title, 1, length(bae_fold_case(:typed))) = bae_fold_case(:typed)
    ORDER BY listed.release_position < coalesce(start.position, 0), listed.release_position
    LIMIT 1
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

/// The release typing `typed` selects in the list `request` shows with `keys`
/// selected: the first whose title or folder name starts with the text, down
/// from below the first of `keys`, or from it when `keeps_selected`. `None`
/// when no release the list shows starts with the text.
pub(crate) fn release_typed(
    sql: &impl bae_store::ReadStatements,
    request: &ImportListRequest,
    keys: &[CandidateKey],
    typed: String,
    keeps_selected: bool,
) -> Result<Option<BridgeImportListRelease>, DbError> {
    let params = shown_params!(
        ShownTypedParams,
        request,
        keys: bae_import::tables::key_hex_list(keys.iter()),
        typed: typed,
        keeps_selected: keeps_selected
    );
    statement_optional(sql, &params)?
        .map(|row| {
            Ok(BridgeImportListRelease {
                candidate_key: Vec::<u8>::from(row.key),
                position: to_u64(row.position, "an import list position")?,
            })
        })
        .transpose()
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
