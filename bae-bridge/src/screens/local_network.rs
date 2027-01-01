//! Whether the system refuses bae the local network, as the host tells it, for
//! the screens that show while no library is open.

use bae_bridge_shared::WatchedValues;

pulled_read! {
    /// Whether the system refuses bae the local network.
    LocalNetworkRefusedSubscription: WatchedValues<bool, bool> => bool,
    converted by |refused: bool| refused,
    built by local_network_refused
}
