//! This device's own registration, as coven's views list it, and what a test
//! waits on of the library's devices, invites and admin changes.

use super::*;

impl Membership {
    /// This device's name, as Your devices lists it.
    pub async fn this_device_name(&self) -> Result<String, DbError> {
        Ok(self.store.read_row(ThisDeviceNameParams {}).await?.name)
    }
}

// The name of this device's own registration.
coven::read!(
    ThisDeviceName,
    r#"
    SELECT own.name
    FROM coven_devices AS own
    WHERE own.is_self AND own.state = 'active'
"#
);

/// A device that can sync, of a person the library still has.
#[cfg(any(test, feature = "test-utils"))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisteredDevice {
    pub id: coven::DeviceId,
    pub name: String,
    /// Whether it is the device that reads.
    pub is_self: bool,
}

// Each device that can sync, of a member the library still has.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    RegisteredDevices { device: coven::DeviceId, is_self: bool },
    r#"
    SELECT d.device, d.name, d.is_self
    FROM coven_devices AS d
    JOIN coven_members AS m ON m.member = d.member
    WHERE d.state = 'active' AND NOT m.removed
"#
);

/// The operation of an invite coven lists: an open one, or one that ended with
/// a sharing refusal nobody has dismissed.
#[cfg(any(test, feature = "test-utils"))]
#[derive(Clone, Debug, PartialEq)]
pub struct InviteOperation {
    pub operation: coven::OperationId,
    /// How a refused invite ended; none for an open one.
    pub outcome: Option<coven::InviteOutcome>,
}

// Each operation of an invite coven lists, in the order it started them.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    ListedInviteOperations,
    r#"
    SELECT invite.*
    FROM @crate::membership::fragments::InviteOperations AS invite
    ORDER BY invite.listed_operation
"#
);

// How many admin changes this device asked for have no outcome yet.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    RunningAdminChanges { running: u32 },
    r#"
    SELECT COUNT(*) AS running
    FROM @crate::membership::fragments::AdminOperationFacts AS change
    WHERE change.outcome IS NULL
"#
);

// The S3 key id the library records for this device's person; no row while it
// records none, or an account.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    OwnAccessKey { access_key_id: Option<String> },
    r#"
    SELECT own.access_key_id
    FROM coven_members AS own
    WHERE own.is_self
"#
);

#[cfg(any(test, feature = "test-utils"))]
impl Membership {
    /// The S3 key id the library records for this device's person, live.
    pub fn subscribe_own_access_key(&self) -> coven::LiveQuery<Option<String>, bae_store::DbError> {
        self.store
            .subscribe_optional(OwnAccessKeyParams {})
            .process(|row| Ok(row.and_then(|row| row.access_key_id)))
    }

    /// The S3 key id the library records for this device's person.
    pub async fn own_access_key(&self) -> Result<Option<String>, DbError> {
        Ok(self
            .store
            .read_rows(OwnAccessKeyParams {})
            .await?
            .into_iter()
            .find_map(|row| row.access_key_id))
    }

    /// The devices that can sync.
    pub async fn registered_devices(&self) -> Result<Vec<RegisteredDevice>, DbError> {
        Ok(self
            .store
            .read_rows(RegisteredDevicesParams {})
            .await?
            .into_iter()
            .map(|row| RegisteredDevice { id: row.device, name: row.name, is_self: row.is_self })
            .collect())
    }

    /// The invites coven lists, live.
    pub fn subscribe_invite_operations(
        &self,
    ) -> coven::LiveQuery<Vec<InviteOperation>, bae_store::DbError> {
        self.store.subscribe(ListedInviteOperationsParams {}).process(|rows| {
            Ok(rows
                .into_iter()
                .map(|row| InviteOperation {
                    operation: coven::OperationId(row.invite.listed_operation),
                    outcome: row.invite.outcome,
                })
                .collect())
        })
    }

    /// How many admin changes this device asked for are still under way, live.
    pub fn subscribe_running_admin_changes(&self) -> coven::LiveQuery<u32, bae_store::DbError> {
        self.store.subscribe_row(RunningAdminChangesParams {}).process(|row| Ok(row.running))
    }
}
