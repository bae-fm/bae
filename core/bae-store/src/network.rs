//! What coven says of the device's network, which the transfer queues and the
//! downloads of people's data wait for, and of the way to the library's
//! storage, which a fetch that lost it and the download queue wait for.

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

// The way to storage as it is now: one row. `coven_sync_status` is a view of
// one row, whose cost does not grow with the library.
coven::read!(
    CurrentWayToStorage {
        network_metered: bool,
        last_pass: Option<coven::LastPass>,
    },
    r#"
    SELECT network.*, told.metered AS network_metered, status.last_pass AS last_pass
    FROM coven_network AS told
    JOIN @crate::network::NetworkUsable AS network
    JOIN coven_sync_status AS status
"#
);

impl From<CurrentWayToStorageRow> for WayToStorage {
    fn from(row: CurrentWayToStorageRow) -> Self {
        Self {
            network_usable: row.network.network_usable,
            network_metered: row.network_metered,
            offline: matches!(row.last_pass, Some(coven::LastPass::Offline { .. })),
        }
    }
}

/// Follow the way to the library's storage.
pub fn subscribe_way_to_storage(store: &Store) -> coven::LiveQuery<WayToStorage, DbError> {
    store.subscribe_row(CurrentWayToStorageParams {}).process(|row| Ok(row.into()))
}

// What a download from the library's storage needs before it is worth a try:
// one row. `computer_away` says that coven's last pass got no answer from the
// computer that keeps the library, whose name is in `storage_location`.
coven::fragment!(
    DownloadWay complete {
        network_usable: Option<bool>,
        computer_away: bool,
        storage_location: Option<coven::StorageConfig>,
    },
    r#"
    SELECT network.network_usable,
           json_extract(CAST(status.last_pass AS TEXT), '$.Offline.failure')
               IS 'ComputerNotReached' AS computer_away,
           status.location AS storage_location
    FROM @crate::network::NetworkUsable AS network
    JOIN coven_sync_status AS status
"#
);

coven::read!(
    CurrentDownloadWay { network_usable: Option<bool>, computer_away: bool },
    r#"
    SELECT way.network_usable, way.computer_away
    FROM @crate::network::DownloadWay AS way
"#
);

/// Whether a download from the library's storage is worth a try.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageInReach {
    /// Whether the device has a usable network; `None` where nothing tells.
    pub network_usable: Option<bool>,
    /// Whether the computer that keeps the library gave coven's last pass no
    /// answer.
    pub computer_away: bool,
}

/// Follow whether a download from the library's storage is worth a try.
pub fn subscribe_storage_in_reach(store: &Store) -> coven::LiveQuery<StorageInReach, DbError> {
    store.subscribe_row(CurrentDownloadWayParams {}).process(|row| {
        Ok(StorageInReach { network_usable: row.network_usable, computer_away: row.computer_away })
    })
}

coven::read!(
    ComputerAway { computer_away: bool, storage_location: Option<coven::StorageConfig> },
    r#"
    SELECT way.computer_away, way.storage_location
    FROM @crate::network::DownloadWay AS way
"#
);

/// The name of the computer that keeps the library, where it gave coven's last
/// pass no answer.
pub async fn computer_away(store: &Store) -> Result<Option<String>, DbError> {
    let way = store.read_row(ComputerAwayParams {}).await?;
    match way.storage_location {
        Some(location) if way.computer_away => {
            keeping_computer_name(&location).map(|name| Some(name.to_owned()))
        }
        _ => Ok(None),
    }
}

/// Whether a request to the computer that keeps the library that failed with
/// `failure` got no answer to what it asked, so that the same request may
/// succeed once the computer is back. A computer that goes to sleep or closes
/// the library in the middle of an exchange leaves the request with a network
/// failure, as a device that is offline does.
pub fn computer_gave_no_answer(failure: coven::StorageFailure) -> bool {
    matches!(
        failure,
        coven::StorageFailure::ComputerNotReached
            | coven::StorageFailure::ComputerUnavailable
            | coven::StorageFailure::Network
    )
}

/// Whether the pass that a retry ran got no answer at any address of the
/// computer that keeps the library.
pub fn pass_reached_no_computer(outcome: &coven::RetryOutcome) -> bool {
    matches!(
        outcome,
        coven::RetryOutcome::Failed(coven::PassFailure::Offline { error })
            if error.failure() == coven::StorageFailure::ComputerNotReached
    )
}

// Whether a computer keeps the library, and whether this one does: one row.
// coven gives no way to the library's storage on the computer that keeps it,
// and one to each other device.
coven::fragment!(
    LibraryKeeper complete { kept_by_a_computer: bool, kept_here: bool },
    r#"
    SELECT json_extract(CAST(status.location AS TEXT), '$.OwnComputer') IS NOT NULL
               AS kept_by_a_computer,
           (json_extract(CAST(status.location AS TEXT), '$.OwnComputer') IS NOT NULL
               AND status.route IS NULL) AS kept_here
    FROM coven_sync_status AS status
"#
);

impl LibraryKeeper {
    /// Whether a computer keeps the library, and not the cloud.
    pub fn is_a_computer(&self) -> bool {
        self.kept_by_a_computer
    }

    /// Whether this computer keeps the library.
    pub fn is_this_computer(&self) -> bool {
        self.kept_here
    }
}

coven::read!(
    CurrentLibraryKeeper,
    r#"
    SELECT keeper.*
    FROM @crate::network::LibraryKeeper AS keeper
"#
);

/// Whether a computer keeps the library, and whether this one does.
pub async fn library_keeper(store: &Store) -> Result<LibraryKeeper, DbError> {
    Ok(store.read_row(CurrentLibraryKeeperParams {}).await?.keeper)
}

/// The name of the computer that keeps a library at `location`, as this device
/// last heard it.
pub fn keeping_computer_name(location: &coven::StorageConfig) -> Result<&str, DbError> {
    match location {
        // A device connects by a list that the computer told it or its code.
        coven::StorageConfig::OwnComputer { addresses: Some(addresses), .. } => {
            Ok(addresses.name())
        }
        _ => Err(DbError::unreadable("the computer that keeps the library", "no name")),
    }
}

#[cfg(test)]
#[path = "network_tests.rs"]
mod tests;
