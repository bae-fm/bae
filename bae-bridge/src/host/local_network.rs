//! The local network as the host uses it: where each library, and each call
//! that adds this device to one, finds the computer that keeps the library.

use bae_bridge_shared::WatchedValues;

use super::*;
use crate::screens::{local_network_refused, LocalNetworkRefusedSubscription};

/// Android's `WifiManager.MulticastLock` for core's searches of the local
/// network, which the app hands the host at launch. Core calls `acquire` as a
/// search starts and `release` as it ends, from threads of its own, and two
/// searches may run at once.
#[cfg(not(desktop))]
#[uniffi::export(callback_interface)]
pub trait BridgeMulticastLock: Send + Sync {
    fn acquire(&self);
    fn release(&self);
}

/// Core's view of the app's lock. A throw from the app is reported: the search
/// goes on, and may find nothing.
#[cfg(not(desktop))]
struct PlatformMulticastLock {
    lock: Box<dyn BridgeMulticastLock>,
    diagnostics: Diagnostics,
}

#[cfg(not(desktop))]
impl bae_own_computer::MulticastLock for PlatformMulticastLock {
    fn acquire(&self) {
        if let Err(failed) = bae_bridge_shared::host_calls::host_call(
            |bug| self.diagnostics.panicked(bug),
            "take the multicast lock",
            || self.lock.acquire(),
        ) {
            tracing::warn!("a search of the local network may hear no answer: {failed}");
        }
    }

    fn release(&self) {
        if let Err(failed) = bae_bridge_shared::host_calls::host_call(
            |bug| self.diagnostics.panicked(bug),
            "give the multicast lock back",
            || self.lock.release(),
        ) {
            tracing::warn!("the system may still hold the multicast lock for bae: {failed}");
        }
    }
}

/// A phone's local network, whose searches take `multicast` where the system
/// asks for a lock.
#[cfg(not(desktop))]
pub(super) fn phone(
    multicast: Option<Box<dyn BridgeMulticastLock>>,
    diagnostics: Diagnostics,
) -> LocalNetwork {
    let multicast = multicast.map(|lock| {
        Arc::new(PlatformMulticastLock { lock, diagnostics: diagnostics.clone() })
            as Arc<dyn bae_own_computer::MulticastLock>
    });
    LocalNetwork::new(diagnostics, multicast)
}

#[uniffi::export]
impl BridgeHost {
    /// The app came to the front, with a library open or with none. Core looks
    /// for the computer that keeps the library again at once, and announces
    /// this computer again when its announcement failed: the person may have
    /// turned the local network on for bae in the system's settings, which the
    /// system tells nobody.
    pub fn came_to_front(&self) {
        self.local_network.came_to_front();
    }

    /// Whether the system refuses bae the local network, as the last search
    /// for a computer heard it, for the screens that show while no library is
    /// open.
    pub fn subscribe_local_network_refused(&self) -> Arc<LocalNetworkRefusedSubscription> {
        local_network_refused(
            WatchedValues::new(
                self.local_network.refusal(),
                bae_app_base::CancellationToken::new(),
                |refused: &bool| Some(*refused),
            ),
            self.operations.clone(),
        )
    }
}
