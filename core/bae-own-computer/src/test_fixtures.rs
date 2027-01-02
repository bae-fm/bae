//! Serving a library on this machine alone, for the tests of this crate and
//! the crates above it.

use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use bae_diagnostics::Diagnostics;
use bae_networks::{NetworkAddress, NetworkError, NetworkLister};
use bae_store::live_query::LiveSource;
use bae_store::Store;
use bae_sync_status::SyncStatus;

use crate::{Keeping, KeptHere, KeptLibrary, LocalNetwork, Machine, ServingStatus};

/// The one network of a test's machine, which no other machine is on.
pub(crate) fn loopback() -> NetworkAddress {
    NetworkAddress { interface: "lo0".into(), address: Ipv4Addr::LOCALHOST, point_to_point: false }
}

/// The addresses in `listed`, as the machine's are read.
pub(crate) fn lister(listed: Arc<Mutex<Vec<NetworkAddress>>>) -> Arc<NetworkLister> {
    Arc::new(move || Ok::<_, NetworkError>(listed.lock().unwrap().clone()))
}

/// A machine on the networks that `networks` lists, whose firewall bae doesn't read.
pub(crate) fn machine(networks: Arc<NetworkLister>) -> Machine {
    Machine { networks, firewall: None, pause: Arc::new(|| Box::pin(std::future::pending())) }
}

/// Serve the library of `store` on this machine alone while this computer
/// keeps it, announced nowhere, by the preferences in the file at `preferences`.
/// `local_network` says when the app comes to the front.
/// A test that serves sets a port of its own, so that tests run side by side.
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
pub async fn keeping_on_loopback(
    store: Store,
    sync_status: SyncStatus,
    preferences: PathBuf,
    local_network: LocalNetwork,
) -> Keeping {
    Keeping::start(
        store,
        sync_status,
        preferences,
        machine(lister(Arc::new(Mutex::new(vec![loopback()])))),
        local_network,
        tokio::runtime::Handle::current(),
        Diagnostics::noop(),
    )
    .await
}

/// The address that `keeping` serves on once it has the port `port`.
pub async fn served_at(keeping: &Keeping, port: u16) -> coven::ComputerAddress {
    let wanted = format!("{}:{port}", Ipv4Addr::LOCALHOST);
    let mut shown = keeping.watch();
    let served = async {
        loop {
            let kept = shown.next().await.expect("the library is open").unwrap();
            if let KeptLibrary::Here(KeptHere {
                status: ServingStatus::Running { addresses, .. },
                ..
            }) = kept
            {
                if addresses.iter().any(|served| served.address == wanted) {
                    return;
                }
            }
        }
    };
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, served)
        .await
        .expect("the library is served at the port");
    wanted.parse().unwrap()
}

/// A search of the local network that finds the computer at one address.
pub struct Finds(pub coven::ComputerAddress);

impl coven::ComputerFinder for Finds {
    fn look(&self, _computer: coven::ComputerKey) -> coven::FoundAddresses {
        Box::pin(futures_util::stream::once(std::future::ready(self.0.clone())))
    }
}
