//! A work as a media browser's item shows it: its title, its composers' names
//! and the cover of the release that shows it.

use bae_store::{DbError, Store};

// A work as a row shows it: its id and title, its composers' names joined in
// credit order, the release whose cover it shows and that cover's version.
coven::fragment!(
    ListedWork {
        composers: Option<String>,
        cover_version: Option<String>,
    },
    r#"
    SELECT work.work_id, work.title, work.composers, work.representative_release_id,
           cover.version AS cover_version
    FROM @bae_records::records::browse_fragments::WorkSummary AS work
    LEFT JOIN @bae_records::records::files::CoverVersion AS cover
           ON cover.id = work.representative_release_id
"#
);

// The work `work` as a media browser's item shows it; no row for a work the
// library does not hold.
coven::read!(
    WorkItemOf(work: String)
    record Option<BridgeWorkSummary> {
        work_id = listed.work_id,
        title = listed.title,
        composer_names = listed.composers,
        representative_cover: Option<crate::types::BridgeImageRef> =
            crate::reads::work_rows::cover(listed),
    },
    r#"
    SELECT listed.*
    FROM @crate::reads::work_rows::ListedWork AS listed
    WHERE listed.work_id = :work
"#
);

/// The cover of the release a work shows the cover of; none when no release
/// performs the work or the release has no cover.
pub(crate) fn cover(listed: ListedWork) -> Option<crate::types::BridgeImageRef> {
    bae_records::cover_ref(&listed.representative_release_id?, listed.cover_version)
}

/// One work as a media browser's item shows it, read once; `None` for a work
/// the library does not hold.
pub async fn find_work_item(
    store: &Store,
    work: &str,
) -> Result<Option<crate::types::BridgeWorkSummary>, DbError> {
    let rows = store.read_rows(WorkItemOfParams { work: work.to_string() }).await?;
    Ok(WorkItemOfRow::records(rows)?)
}

#[cfg(test)]
#[path = "work_rows_tests.rs"]
mod tests;
