//! The storage the library records, as the Storage and Sync settings and the
//! invitations show it.

use crate::types::{BridgeMemberAccess, BridgeStorageLocation};
use bae_store::{DbError, Store};

// The location recorded on this device, with its account and folder labels, as
// coven's sync status row holds it, none while no storage is set up, and this
// person's access as the library records it, their member row's `account` and
// `access_key_id`. It reads coven's two views directly: the sync status
// fragment joins a view that coven reruns as files transfer, which would rerun
// this read with each of them.
coven::read!(
    RecordedStorageShown {
        location: Option<coven::StorageConfig>,
        account: Option<String>,
        access_key_id: Option<String>,
    }
    record Option<BridgeRecordedStorage> {
        location: Option<crate::types::BridgeStorageLocation> =
            crate::reads::recorded_storage::location(location),
        access: Option<crate::types::BridgeMemberAccess> =
            crate::reads::recorded_storage::access(account, access_key_id)?,
    },
    r#"
    SELECT status.location, member.account, member.access_key_id
    FROM coven_sync_status AS status
    LEFT JOIN coven_members AS member ON member.is_self = 1
"#
);

pub(crate) fn location(location: Option<coven::StorageConfig>) -> Option<BridgeStorageLocation> {
    location.map(BridgeStorageLocation::from_core)
}

pub(crate) fn access(
    account: Option<String>,
    access_key_id: Option<String>,
) -> Result<Option<BridgeMemberAccess>, DbError> {
    let access = coven::MemberAccess::from_columns(account, access_key_id)
        .map_err(|error| DbError::unreadable("this person's access to storage", error))?;
    Ok(access.map(BridgeMemberAccess::from_core))
}

/// The one row of what the library records.
fn storage_of(
    rows: Vec<RecordedStorageShownRow>,
) -> Result<crate::types::BridgeRecordedStorage, DbError> {
    RecordedStorageShownRow::records(rows)?
        .ok_or_else(|| DbError::unreadable("the recorded storage", "no row"))
}

/// The recorded storage, as stored now.
pub async fn recorded_storage(
    store: &Store,
) -> Result<crate::types::BridgeRecordedStorage, DbError> {
    store
        .read(|sql| storage_of(bae_store::statement_rows(&sql, &RecordedStorageShownParams {})?))
        .await
}

/// Follow [`recorded_storage`]: the first value at once, then one after each
/// write that changes it.
pub fn subscribe_recorded_storage(
    store: &Store,
) -> coven::LiveQuery<crate::types::BridgeRecordedStorage, DbError> {
    store.subscribe(RecordedStorageShownParams {}).process(storage_of)
}

#[cfg(test)]
#[path = "recorded_storage_tests.rs"]
mod tests;
