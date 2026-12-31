//! What coven says of the device's network, which the transfer queues and the
//! downloads of people's data wait for, and of the way to the library's
//! storage, which a fetch that lost it waits for.

use crate::{DbError, Store};

// Whether coven says the device has a usable network: one row, NULL where
// nothing tells.
coven::fragment!(
    NetworkUsable complete { network_usable: Option<bool> },
    r#"
    SELECT (SELECT usable FROM coven_network) AS network_usable
"#
);

// The network as it is now: one row.
coven::read!(
    CurrentNetwork,
    r#"
    SELECT network.*
    FROM @crate::network::NetworkUsable AS network
"#
);

/// Follow whether coven says the device has a usable network; `None` where
/// nothing tells.
pub fn subscribe_network_usable(store: &Store) -> coven::LiveQuery<Option<bool>, DbError> {
    store.subscribe_row(CurrentNetworkParams {}).process(|row| Ok(row.network.network_usable))
}

// Whether coven says this device is offline, with or without unsent changes:
// its last pass got no answer from storage. One row.
coven::fragment!(
    StorageOffline complete { offline: bool },
    r#"
    SELECT shown.state IN ('offline', 'offline_with_unsent_changes') AS offline
    FROM coven_sync_state AS shown
"#
);

/// What coven says of the way from this device to the library's storage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WayToStorage {
    /// Whether the device has a usable network; `None` where nothing tells.
    pub network_usable: Option<bool>,
    /// Whether the network bills by the byte, as cellular does.
    pub network_metered: bool,
    /// Whether coven's last pass got no answer from storage.
    pub offline: bool,
}

// The way to storage as it is now: one row.
coven::read!(
    CurrentWayToStorage { network_metered: bool },
    r#"
    SELECT network.*, told.metered AS network_metered, storage.*
    FROM coven_network AS told
    JOIN @crate::network::NetworkUsable AS network
    JOIN @crate::network::StorageOffline AS storage
"#
);

/// Follow the way to the library's storage.
pub fn subscribe_way_to_storage(store: &Store) -> coven::LiveQuery<WayToStorage, DbError> {
    store.subscribe_row(CurrentWayToStorageParams {}).process(|row| {
        Ok(WayToStorage {
            network_usable: row.network.network_usable,
            network_metered: row.network_metered,
            offline: row.storage.offline,
        })
    })
}
