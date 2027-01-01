use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeError, BridgeExternalAddressOutcome, BridgeServedNetwork, BridgeSync,
};

/// The calls for a library that this computer keeps for the person's other devices.
pub trait LibraryKeeping: Send + Sync + 'static {
    /// Have core read again whether the system's firewall lets devices in, as the page that shows
    /// it opens.
    fn check_firewall(&self);
    /// Have devices connect on this network.
    fn set_network(
        self: Arc<Self>,
        network: BridgeServedNetwork,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Listen on this port, which is not 0.
    fn set_port(
        self: Arc<Self>,
        port: u16,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Tell devices that they reach this computer at this address from away, as the person typed
    /// it; an empty one takes the address back.
    fn set_external_address(
        self: Arc<Self>,
        address: String,
    ) -> impl Future<Output = Result<BridgeExternalAddressOutcome, BridgeError>> + Send + 'static;
    /// Try again what failed, listening or announcing this computer.
    fn retry_serving(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
}

impl LibraryKeeping for BridgeSync {
    fn check_firewall(&self) {
        BridgeSync::check_firewall(self);
    }

    async fn set_network(self: Arc<Self>, network: BridgeServedNetwork) -> Result<(), BridgeError> {
        self.set_served_network(network).await
    }

    async fn set_port(self: Arc<Self>, port: u16) -> Result<(), BridgeError> {
        self.set_serving_port(port).await
    }

    async fn set_external_address(
        self: Arc<Self>,
        address: String,
    ) -> Result<BridgeExternalAddressOutcome, BridgeError> {
        BridgeSync::set_external_address(self, address).await
    }

    async fn retry_serving(self: Arc<Self>) -> Result<(), BridgeError> {
        BridgeSync::retry_serving(self).await
    }
}
