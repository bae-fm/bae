//! Whether the system refuses bae the local network, as the host tells it, for
//! the screens that show while no library is open.

use bae_app_base::CancellationToken;
use bae_bridge_shared::{BridgeError, PulledRead};
use bae_own_computer::RefusalWatch;
use bae_store::live_query::ReadDelivery;

/// One subscriber's pulls of whether the system refuses bae the local network:
/// the first answers with what it does now, and each later one waits for a
/// change.
pub struct RefusalPulls {
    refusal: tokio::sync::Mutex<RefusalWatch>,
    stop: CancellationToken,
}

impl RefusalPulls {
    pub(crate) fn new(refusal: RefusalWatch) -> Self {
        Self { refusal: tokio::sync::Mutex::new(refusal), stop: CancellationToken::new() }
    }
}

impl PulledRead for RefusalPulls {
    type Value = bool;

    async fn next(&self) -> Result<bool, BridgeError> {
        tokio::select! {
            biased;
            () = self.stop.cancelled() => Err(BridgeError::Cancelled),
            refused = async { self.refusal.lock().await.next().await } => {
                refused.ok_or(BridgeError::Cancelled)
            }
        }
    }

    async fn cancel(&self) -> Result<(), BridgeError> {
        self.stop.cancel();
        Ok(())
    }

    /// What the local network says, which no live query reads.
    fn delivery(&self) -> Option<&ReadDelivery> {
        None
    }
}

pulled_read! {
    /// Whether the system refuses bae the local network.
    LocalNetworkRefusedSubscription: RefusalPulls => bool,
    converted by |refused: bool| refused,
    built by local_network_refused
}

#[cfg(test)]
#[path = "local_network_tests.rs"]
mod tests;
