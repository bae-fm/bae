//! The candidate bae identifies first, as the import list orders them.

use bae_import::import_list::list_items::order_name;
use bae_import::{CandidateKey, ImportListOrder};
use bae_store::{statement_optional, DbError};

// The first release being identified in the order `list_order` names.
coven::read!(
    FirstIdentifying(list_order: String) { key: bae_import::CandidateKey },
    r#"
    SELECT identifying.release_key AS key
    FROM @bae_import_list::identifying::IdentifyingReleases(list_order: :list_order)
        AS identifying
    ORDER BY identifying.identifying_position
    LIMIT 1
"#
);

/// The first candidate being identified in the order `order` runs, every
/// tab's rows unfiltered, Found's first: `None` for none.
pub(crate) fn first_identifying(
    sql: &impl bae_store::ReadStatements,
    order: ImportListOrder,
) -> Result<Option<CandidateKey>, DbError> {
    let params = FirstIdentifyingParams { list_order: order_name(order) };
    Ok(statement_optional(sql, &params)?.map(|row| row.key))
}

#[cfg(test)]
#[path = "first_identifying_tests.rs"]
mod tests;
