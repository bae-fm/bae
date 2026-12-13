//! A work and a track as their rows show them.

use bae_store::{DbError, Store};

// The work `work` as a media browser's item shows it; no row for a work the
// library does not hold.
coven::read!(
    WorkItemOf(work: String),
    r#"
    SELECT listed.*
    FROM @bae_bridge_shared::reads::work_rows::ListedWork AS listed
    WHERE listed.work_id = :work
"#
);

/// The work a [`WorkItemOf`] read found; `None` when it found none.
pub(crate) fn work_item(
    row: Option<WorkItemOfRow>,
) -> Result<Option<crate::types::BridgeWorkSummary>, DbError> {
    Ok(row.map(|row| row.listed.record()).transpose()?)
}

/// One work as a media browser's item shows it, read once; `None` for a work
/// the library does not hold.
pub async fn find_work_item(
    store: &Store,
    work: &str,
) -> Result<Option<crate::types::BridgeWorkSummary>, DbError> {
    let rows = store.read_rows(WorkItemOfParams { work: work.to_string() }).await?;
    work_item(rows.into_iter().next())
}

#[cfg(test)]
#[path = "work_rows_tests.rs"]
mod tests;
