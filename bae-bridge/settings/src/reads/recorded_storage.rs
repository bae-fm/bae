//! The storage the library records, as the Storage and Sync settings and the
//! invitations show it.

use crate::types::BridgeMemberAccess;
use bae_bridge_shared::BridgeStorageLocation;
use bae_store::{DbError, Store};

// This person's access as the library records it: their member row's
// `account` and `access_key_id`.
coven::fragment!(
    RecordedAccess { account: sql, access_key_id: sql },
    r#"
    SELECT member.account, member.access_key_id
    FROM @bae_members::membership::fragments::Member AS member
    WHERE member.is_self
"#
);

// The location recorded on this device, whether this computer is that location,
// and this person's access.
coven::read!(
    RecordedStorageShown {
        location: Option<coven::StorageConfig>,
        kept_here: bool,
        account: Option<String>,
        access_key_id: Option<String>,
    }
    record Option<BridgeRecordedStorage> {
        location: Option<bae_bridge_shared::BridgeStorageLocation> =
            crate::reads::recorded_storage::location(location, kept_here)?,
        access: Option<crate::types::BridgeMemberAccess> =
            crate::reads::recorded_storage::access(account, access_key_id)?,
    },
    r#"
    SELECT recorded.location, keeper.kept_here, access.account, access.access_key_id
    FROM @bae_sync_status::sync_status::fragments::RecordedLocation AS recorded
    JOIN @bae_store::network::LibraryKeeper AS keeper ON 1
    LEFT JOIN @crate::reads::recorded_storage::RecordedAccess AS access ON 1
"#
);

pub(crate) fn location(
    location: Option<coven::StorageConfig>,
    kept_here: bool,
) -> Result<Option<BridgeStorageLocation>, DbError> {
    if kept_here {
        return Ok(Some(BridgeStorageLocation::KEPT_HERE));
    }
    location.map(BridgeStorageLocation::from_core).transpose()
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
