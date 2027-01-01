//! The sync status as one statement: coven's sync state, joined to what the
//! library holds beside it, in one row.

use super::fragments::{CurrentSyncStatus, StartFailure};
use super::*;
use crate::kept_by::Barriers;

coven::read!(
    LibrarySyncStatus,
    r#"
    SELECT current.*
    FROM @crate::sync_status::fragments::CurrentSyncStatus AS current
"#
);

/// The sync status as one read of the library sees it.
pub fn sync_status_on(sql: &ReadContext<'_>) -> Result<SyncStatusSnapshot, DbError> {
    bae_store::statement_row(sql, &LibrarySyncStatusParams {})?.current.into_snapshot()
}

/// Follow the sync status: one live query that joins coven's sync state to
/// the library's rows.
pub fn subscribe_sync_status(
    store: &bae_store::Store,
) -> coven::LiveQuery<SyncStatusSnapshot, DbError> {
    store.subscribe_row(LibrarySyncStatusParams {}).process(|row| row.current.into_snapshot())
}

impl CurrentSyncStatus {
    /// The sync status the fragment's row gives.
    pub fn into_snapshot(self) -> Result<SyncStatusSnapshot, DbError> {
        let kept_by = self.kept_by()?;
        let Self {
            state,
            offline: _,
            last_synced,
            effect,
            cooling_until,
            location,
            route: _,
            barriers,
            own,
            failure,
            setup,
        } = self;
        let barriers = Barriers::from(barriers);
        // A network that the person can turn on shows before the failure.
        let own = own.filter(|_| !barriers.local_network_refused);
        let state = own.map_or(state, |own| {
            let record = coven::PendingRecord { cause: own.cause, ..own.record };
            coven::SyncState::Failed(coven::SyncCause::Pending(record))
        });
        Ok(SyncStatusSnapshot {
            coven: coven::SyncStatus {
                state,
                last_synced: last_synced.map(coven::stored_time).transpose()?,
            },
            error: failure.map(StartFailure::into_error).transpose()?,
            retry_effect: coven::RetryEffect::from_columns(&effect, cooling_until)?,
            storage_setup: setup.state()?,
            location,
            kept_by,
            barriers,
        })
    }
}

#[cfg(test)]
#[path = "status_query_tests.rs"]
mod tests;
