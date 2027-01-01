//! Serving a library on this machine alone, for the tests of this crate and
//! the crates above it.

use std::net::{Ipv4Addr, TcpListener};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use bae_diagnostics::Diagnostics;
use bae_networks::{NetworkAddress, NetworkError, NetworkLister};
use bae_store::live_query::LiveSource;
use bae_store::Store;
use bae_sync_status::SyncStatus;

use crate::{Keeping, KeptHere, LocalNetwork, ServingStatus};

/// The one network of a test's machine, which no other machine is on.
pub(crate) fn loopback() -> NetworkAddress {
    NetworkAddress { interface: "lo0".into(), address: Ipv4Addr::LOCALHOST, point_to_point: false }
}

/// The addresses in `listed`, as the machine's are read.
pub(crate) fn lister(listed: Arc<Mutex<Vec<NetworkAddress>>>) -> Arc<NetworkLister> {
    Arc::new(move || Ok::<_, NetworkError>(listed.lock().unwrap().clone()))
}

/// A port no program has now.
pub fn free_port() -> u16 {
    TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap().local_addr().unwrap().port()
}

/// Serve the library of `store` on this machine alone while this computer
/// keeps it, announced nowhere. The first call for the preferences at
/// `preferences` picks a port no program has, so that tests run side by side;
/// a later one serves on that port again, as an app that opens the library
/// again does.
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
pub async fn keeping_on_loopback(
    store: Store,
    sync_status: SyncStatus,
    preferences: PathBuf,
) -> Keeping {
    let first = !preferences.exists();
    let keeping = Keeping::start(
        store,
        sync_status,
        preferences,
        lister(Arc::new(Mutex::new(vec![loopback()]))),
        LocalNetwork::empty(Diagnostics::noop()),
        tokio::runtime::Handle::current(),
        Diagnostics::noop(),
    )
    .await;
    if first {
        keeping.set_port(free_port()).await.unwrap();
    }
    keeping
}

/// The address that `keeping` serves on once it has the port `port`.
pub async fn served_at(keeping: &Keeping, port: u16) -> coven::ComputerAddress {
    let wanted = format!("{}:{port}", Ipv4Addr::LOCALHOST);
    let mut shown = keeping.watch();
    let served = async {
        loop {
            let kept = shown.next().await.expect("the library is open").unwrap();
            if let Some(KeptHere { status: ServingStatus::Running { addresses, .. }, .. }) = kept {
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
