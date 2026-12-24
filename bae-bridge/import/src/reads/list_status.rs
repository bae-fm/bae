//! What the chrome around the import list shows beside its rows: how far the
//! identifications and imports in flight have got, and whether bae watches any
//! folder and Found has groups.

use bae_store::{DbError, Store};

// How far the identification batch has got and how many imports are in
// flight, as the apps show them.
coven::fragment!(
    ShownImportCounts {
        identified: u32,
        admitted: u32,
        identified_fraction: f64,
        imports_in_flight: u32,
    }
    record BridgeImportCounts {
        identified,
        admitted,
        identified_fraction,
        imports_in_flight,
    },
    r#"
    SELECT progress.identified, progress.admitted, progress.identified_fraction,
           progress.imports_in_flight
    FROM @bae_import_tables::import_state::row_fragments::ImportProgress AS progress
"#
);

coven::read!(
    ImportCounts,
    r#"
    SELECT counts.*
    FROM @crate::reads::list_status::ShownImportCounts AS counts
"#
);

// Whether bae watches any folder and whether Found has groups, as the apps
// show them.
coven::fragment!(
    ShownQueueSummary {
        has_watched_folders: bool,
        has_groups: bool,
    }
    record BridgeImportQueueSummary {
        has_watched_folders,
        has_groups,
    },
    r#"
    SELECT presence.has_watched_folders, presence.has_groups
    FROM @bae_import_list::fragments::ListPresence AS presence
"#
);

coven::read!(
    QueueSummary,
    r#"
    SELECT summary.*
    FROM @crate::reads::list_status::ShownQueueSummary AS summary
"#
);

/// How far the identifications and imports in flight have got, live. Each
/// identification's ending moves the count and nothing the list shows, so the
/// counts are read apart from the list.
pub(crate) fn subscribe_import_counts(
    store: &Store,
) -> coven::LiveQuery<BridgeImportCounts, DbError> {
    store.subscribe_row(ImportCountsParams {}).process(|row| Ok(row.counts.record()?))
}

/// Whether bae watches any folder and whether Found has groups, live. The
/// summary has its own live query, so the rows a scan writes do not rerun it.
pub(crate) fn subscribe_queue_summary(
    store: &Store,
) -> coven::LiveQuery<BridgeImportQueueSummary, DbError> {
    store.subscribe_row(QueueSummaryParams {}).process(|row| Ok(row.summary.record()?))
}

#[cfg(test)]
#[path = "list_status_tests.rs"]
mod tests;
