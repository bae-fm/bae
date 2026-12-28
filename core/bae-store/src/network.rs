//! What coven says of the device's network, which the transfer queues and the
//! downloads of people's data wait for.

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
