//! A list's sort as its compiled statements take it: the person's criteria in
//! the order they stack, and the key of a row in that order.

use bae_bridge_shared::BridgeSortDirection;
use bae_store::list_windows::{OrderKey, SortValue};
use bae_store::DbError;

/// The criteria in the order they stack, the first foremost. A field named
/// again orders no two rows its first naming left tied, so only that one
/// counts.
pub(crate) fn stacked<F: Copy + PartialEq>(
    criteria: impl IntoIterator<Item = (F, BridgeSortDirection)>,
) -> Vec<(F, BridgeSortDirection)> {
    let mut stacked: Vec<(F, BridgeSortDirection)> = Vec::new();
    for (field, direction) in criteria {
        if !stacked.iter().any(|(held, _)| *held == field) {
            stacked.push((field, direction));
        }
    }
    stacked
}

/// What a statement multiplies a count by to sort it `direction`: 1 or -1.
pub(crate) fn count_sign(direction: BridgeSortDirection) -> i64 {
    match direction {
        BridgeSortDirection::Ascending => 1,
        BridgeSortDirection::Descending => -1,
    }
}

/// The key of the row `id` with the value `terms` for each term of the order
/// before the id.
pub(crate) fn row_key<const N: usize>(terms: [SortValue; N], id: String) -> OrderKey {
    let mut values = Vec::from(terms);
    values.push(SortValue::Text(id));
    OrderKey::new(values)
}

/// The values `key` has, as the statements bind them: each term's and the id.
pub(crate) fn row_key_values<const N: usize>(
    key: &OrderKey,
) -> Result<([SortValue; N], String), DbError> {
    let unreadable = || DbError::unreadable("a list key", key.values());
    let [terms @ .., SortValue::Text(id)] = key.values() else {
        return Err(unreadable());
    };
    let terms = <[SortValue; N]>::try_from(terms.to_vec()).map_err(|_| unreadable())?;
    Ok((terms, id.clone()))
}
