//! Which computer keeps the library, where a computer does, and what keeps
//! this device and the library's other devices from each other.

use bae_store::DbError;
use rusqlite::types::Value;

use crate::sync_status::fragments::CurrentSyncStatus;
use crate::sync_status::SyncStatus;

/// The computer that keeps the library, as this device knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeptBy {
    /// This one.
    ThisComputer,
    Another(KeepingComputer),
}

/// Another computer that keeps the library.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeepingComputer {
    /// What its person calls it, as this device last heard.
    pub name: String,
    /// Which kind of address carries this device's connection to it now.
    pub route: coven::ComputerRoute,
}

// What keeps this device and the library's other devices from each other, in
// one row.
coven::fragment!(
    StandingBarriers { unreachable: bool, local_network_refused: bool },
    r#"
    SELECT EXISTS (SELECT 1 FROM sync_unreachable) AS unreachable,
           EXISTS (SELECT 1 FROM sync_local_network_refused) AS local_network_refused
"#
);

/// What keeps this device and the library's other devices from each other.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Barriers {
    /// No device can connect to this computer, which keeps the library.
    pub unreachable: bool,
    /// The system refuses bae the local network, so this device cannot look
    /// for the computer that keeps the library there.
    pub local_network_refused: bool,
}

impl From<StandingBarriers> for Barriers {
    fn from(row: StandingBarriers) -> Self {
        let StandingBarriers { unreachable, local_network_refused } = row;
        Self { unreachable, local_network_refused }
    }
}

impl KeptBy {
    /// The computer that keeps a library at `location`; none for one in the
    /// cloud. `route` is coven's way to it, which the keeping computer alone
    /// has none of.
    pub(crate) fn at(
        location: Option<&coven::StorageConfig>,
        route: Option<coven::ComputerRoute>,
    ) -> Result<Option<Self>, DbError> {
        let Some(location @ coven::StorageConfig::OwnComputer { .. }) = location else {
            return Ok(None);
        };
        let Some(route) = route else { return Ok(Some(Self::ThisComputer)) };
        let name = bae_store::network::keeping_computer_name(location)?.to_owned();
        Ok(Some(Self::Another(KeepingComputer { name, route })))
    }
}

// What this device is called, and the library's recorded location: one row
// once the library has storage.
coven::read!(
    LocationAndName {
        location: Option<coven::StorageConfig>,
        route: Option<coven::ComputerRoute>,
    },
    r#"
    SELECT status.location, status.route, device.name
    FROM coven_sync_status AS status
    JOIN coven_devices AS device ON device.is_self
"#
);

/// This computer as the one that keeps the library.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeepingHere {
    /// The key that the library's other devices know it by.
    pub key: coven::ComputerKey,
    /// What the library calls this device.
    pub name: String,
}

impl KeepingHere {
    fn of(row: Option<LocationAndNameRow>) -> Option<Self> {
        let LocationAndNameRow { location, route, name } = row?;
        match (location, route) {
            (Some(coven::StorageConfig::OwnComputer { key, .. }), None) => Some(Self { key, name }),
            _ => None,
        }
    }
}

impl SyncStatus {
    /// Whether this computer keeps the library, and under which name: none
    /// while the library is elsewhere, or only on this device.
    pub async fn keeping_here(&self) -> Result<Option<KeepingHere>, DbError> {
        self.store()
            .read(|sql| {
                Ok(KeepingHere::of(bae_store::statement_optional(&sql, &LocationAndNameParams {})?))
            })
            .await
    }

    /// Follow [`Self::keeping_here`].
    pub fn follow_keeping_here(&self) -> coven::LiveQuery<Option<KeepingHere>, DbError> {
        self.store()
            .subscribe_optional(LocationAndNameParams {})
            .process(|row| Ok(KeepingHere::of(row)))
    }
}

const SINGLETON: Value = Value::Integer(1);

impl SyncStatus {
    /// Say whether no device can connect to this computer, which keeps the
    /// library.
    pub async fn record_unreachable(&self, unreachable: bool) -> Result<(), DbError> {
        self.record_fact("sync_unreachable", unreachable).await
    }

    /// Say whether the system refuses bae the local network.
    pub async fn record_local_network_refused(&self, refused: bool) -> Result<(), DbError> {
        self.record_fact("sync_local_network_refused", refused).await
    }

    async fn record_fact(&self, table: &'static str, holds: bool) -> Result<(), DbError> {
        self.store()
            .change_host_tables(move |rows| {
                if holds {
                    rows.put(table, vec![SINGLETON]);
                } else {
                    rows.delete(table, &[SINGLETON]);
                }
            })
            .await
    }
}

impl CurrentSyncStatus {
    /// The computer that keeps the library, where a computer does.
    pub fn kept_by(&self) -> Result<Option<KeptBy>, DbError> {
        KeptBy::at(self.location.as_ref(), self.route)
    }
}

#[cfg(test)]
#[path = "kept_by_tests.rs"]
mod tests;
