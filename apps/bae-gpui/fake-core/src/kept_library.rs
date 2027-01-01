use std::sync::{Arc, Mutex};

use bae_gpui_bae_kit::{
    BridgeDiscovery, BridgeError, BridgeExternalAddressOutcome, BridgeKeptHere, BridgeKeptLibrary,
    BridgeServedNetwork, BridgeServing,
};
use bae_gpui_bae_kit_store::PulledValues;
use bae_gpui_services::library_keeping::LibraryKeeping;

use crate::{session_read::SessionRead, FakeSync, OwedAnswers};

/// Whether the fake computer keeps the library, and how it serves it, which each session's read
/// answers.
pub struct FakeKeptLibrary {
    kept: Mutex<SessionRead<BridgeKeptLibrary>>,
    /// What each change to how the library is served answers.
    pub save: Mutex<Result<(), BridgeError>>,
}

impl Default for FakeKeptLibrary {
    fn default() -> Self {
        Self {
            kept: Mutex::new(SessionRead::new(Ok(BridgeKeptLibrary::Elsewhere))),
            save: Mutex::new(Ok(())),
        }
    }
}

impl FakeKeptLibrary {
    /// A library that this computer just began to keep: on each network, with no address yet.
    fn just_kept() -> BridgeKeptHere {
        BridgeKeptHere {
            network: BridgeServedNetwork::Every,
            port: 4610,
            external: None,
            networks: Some(Vec::new()),
            serving: BridgeServing::Running { addresses: Vec::new(), firewall: None },
            discovery: BridgeDiscovery::Announced,
        }
    }

    pub fn publish(&self, kept: BridgeKeptLibrary) {
        self.kept.lock().unwrap().publish(kept);
    }

    /// Begins to keep a library that was kept elsewhere. One that a test gave how it is served
    /// stays as it is.
    pub(crate) fn begin(&self) {
        let mut kept = self.kept.lock().unwrap();
        if kept.get() == Ok(BridgeKeptLibrary::Elsewhere) {
            kept.publish(BridgeKeptLibrary::Here { kept: Self::just_kept() });
        }
    }

    pub(crate) fn subscribe(&self, line: &OwedAnswers) -> Arc<PulledValues<BridgeKeptLibrary>> {
        self.kept.lock().unwrap().subscribe(line, "subscribe_kept_library")
    }

    fn change(&self, edit: impl FnOnce(&mut BridgeKeptHere)) -> Result<(), BridgeError> {
        self.save.lock().unwrap().clone()?;
        self.kept.lock().unwrap().change(|library| {
            let BridgeKeptLibrary::Here { kept } = library else {
                panic!("the section of a library kept here is on no other library's page");
            };
            edit(kept);
            Ok(())
        })
    }
}

impl LibraryKeeping for FakeSync {
    fn check_firewall(&self) {
        self.line.record_infallible("check_firewall");
    }

    async fn set_network(self: Arc<Self>, network: BridgeServedNetwork) -> Result<(), BridgeError> {
        self.line
            .write("set_served_network", &format!("{network:?}"), || {
                self.kept.change(|kept| kept.network = network.clone())
            })
            .await
    }

    async fn set_port(self: Arc<Self>, port: u16) -> Result<(), BridgeError> {
        self.line
            .write("set_serving_port", &port.to_string(), || {
                self.kept.change(|kept| kept.port = port)
            })
            .await
    }

    /// Takes each text without a space in it as an address.
    async fn set_external_address(
        self: Arc<Self>,
        address: String,
    ) -> Result<BridgeExternalAddressOutcome, BridgeError> {
        self.line
            .write("set_external_address", &address, || {
                if address.contains(' ') {
                    return Ok(BridgeExternalAddressOutcome::NotAnAddress);
                }
                let stored = Some(address.clone()).filter(|address| !address.is_empty());
                self.kept.change(|kept| kept.external = stored)?;
                Ok(BridgeExternalAddressOutcome::Saved)
            })
            .await
    }

    async fn retry_serving(self: Arc<Self>) -> Result<(), BridgeError> {
        self.line.write("retry_serving", "", || Ok(())).await
    }
}
