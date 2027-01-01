//! A library that this computer keeps, served on loopback.

use std::net::{Ipv4Addr, TcpListener};
use std::sync::Mutex;

use super::*;
use crate::serving::ServedAddress;
use crate::test_fixtures::{free_port, lister, loopback};
use bae_local_discovery::{Interfaces, MdnsPort, Transport};
use bae_networks::NetworkAddress;
use bae_store::test_fixtures::temp_db;
use bae_util::test_channels::HANG_GUARD;

/// The one network of these tests: loopback, as an interface that the test
/// takes away and brings back, with mDNS on a port of the test's own.
pub(crate) struct TestNetwork {
    mdns: std::net::UdpSocket,
    listed: Arc<Mutex<Vec<NetworkAddress>>>,
}

impl TestNetwork {
    pub(crate) fn new() -> Self {
        // The port is shared with the daemons of the test, as in
        // bae-local-discovery's own tests.
        let mdns = std::net::UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).unwrap();
        #[cfg(unix)]
        {
            let shared = socket2::SockRef::from(&mdns);
            shared.set_reuse_address(true).unwrap();
            shared.set_reuse_port(true).unwrap();
        }
        Self { mdns, listed: Arc::new(Mutex::new(vec![loopback()])) }
    }

    pub(crate) fn local_network(&self) -> LocalNetwork {
        let port = MdnsPort(self.mdns.local_addr().unwrap().port());
        let interfaces = Interfaces::At(vec![Ipv4Addr::LOCALHOST]);
        LocalNetwork::over(Some(Transport { port, interfaces }), Diagnostics::noop(), None)
    }
}

/// An open library with its [`Keeping`].
pub(crate) struct Kept {
    store: Store,
    pub(crate) keeping: Keeping,
    pub(crate) key: coven::ComputerKey,
    port: u16,
    shown: KeptHereWatch,
    _directory: bae_util::test_files::TestFolder,
}

/// A library kept nowhere yet, whose person chose a free port before it is
/// set up, so that tests run side by side.
async fn library(
    network: &TestNetwork,
) -> (Store, SyncStatus, Keeping, bae_util::test_files::TestFolder, u16) {
    let (store, directory) = temp_db(bae_sync_status::test_fixtures::TEST_SCHEMA).await;
    let sync_status = bae_sync_status::test_fixtures::test_sync_status(&store);
    let path = directory.path().join("serving.json");
    let port = free_port();
    PreferencesFile::new(path.clone(), Diagnostics::noop())
        .write(ServingPreferences { port, ..ServingPreferences::default() })
        .await
        .unwrap();
    let keeping = Keeping::start(
        store.clone(),
        sync_status.clone(),
        path,
        lister(network.listed.clone()),
        network.local_network(),
        tokio::runtime::Handle::current(),
        Diagnostics::noop(),
    )
    .await;
    (store, sync_status, keeping, directory, port)
}

impl Kept {
    pub(crate) async fn serving(network: &TestNetwork) -> Self {
        let (store, _, keeping, directory, port) = library(network).await;
        keeping.keep_library(&|_| ()).await.unwrap();
        let Some(coven::StorageConfig::OwnComputer { key, .. }) =
            store.storage_config().await.unwrap()
        else {
            panic!("this computer keeps the library");
        };
        let shown = keeping.watch();
        Self { store, keeping, key, port, shown, _directory: directory }
    }

    pub(crate) fn address(&self) -> String {
        format!("127.0.0.1:{}", self.port)
    }

    /// Wait until the page shows what `wanted` accepts.
    async fn shows(&mut self, wanted: impl Fn(&KeptHere) -> bool) -> KeptHere {
        tokio::time::timeout(HANG_GUARD, async {
            loop {
                let shown = self.shown.next().await.expect("the library is open").unwrap();
                if let Some(shown) = shown.filter(&wanted) {
                    return shown;
                }
            }
        })
        .await
        .expect("the page never showed it")
    }

    async fn unreachable(&self) -> bool {
        self.store
            .read(|sql| bae_sync_status::sync_status_on(&sql))
            .await
            .unwrap()
            .barriers
            .unreachable
    }

    pub(crate) async fn close(self) {
        self.keeping.shutdown().await;
        self.store.close().await.unwrap();
    }
}

fn running(kept: &KeptHere) -> bool {
    matches!(kept.status, ServingStatus::Running { .. })
}

/// Setup ends with devices able to connect, and the code it ends on says
/// where.
#[tokio::test(flavor = "multi_thread")]
async fn setup_ends_with_the_library_served() {
    let network = TestNetwork::new();
    let (store, _, keeping, directory, port) = library(&network).await;
    let mut shown = keeping.watch();
    assert_eq!(shown.next().await.unwrap().unwrap(), None);

    let setup = keeping.keep_library(&|_| ()).await.unwrap();

    let code = setup.restore_code.as_str();
    let coven::CodeInfo::Restore(code) = coven::decode_code_info(code).unwrap() else {
        panic!("a setup ends on a restore code");
    };
    let coven::StorageConfig::OwnComputer { addresses: Some(addresses), .. } = code.location else {
        panic!("the code has the computer's addresses");
    };
    assert_eq!(addresses.local()[0].to_string(), format!("127.0.0.1:{port}"));
    let kept = shown.next().await.unwrap().unwrap().expect("this computer keeps the library");
    assert_eq!(
        kept.status,
        ServingStatus::Running {
            addresses: vec![ServedAddress {
                address: format!("127.0.0.1:{port}"),
                interface: "lo0".into()
            }],
            external: None,
        }
    );
    assert_eq!(kept.discovery, Discovery::Announced);
    keeping.shutdown().await;
    assert!(store.serving().is_none());
    store.close().await.unwrap();
    drop(directory);
}

/// A port another program has is tried again until it is free, and meanwhile
/// no device can connect.
#[tokio::test(flavor = "multi_thread")]
async fn a_taken_port_is_tried_until_it_is_free() {
    let network = TestNetwork::new();
    let mut kept = Kept::serving(&network).await;
    let taken = TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0)).unwrap();
    let port = taken.local_addr().unwrap().port();
    kept.keeping.set_port(port).await.unwrap();

    let shown =
        kept.shows(|now| now.status == ServingStatus::NotRunning(NotRunning::PortTaken)).await;
    assert_eq!((shown.preferences.port, shown.discovery), (port, Discovery::Nowhere));
    assert!(kept.unreachable().await);

    drop(taken);
    kept.shows(running).await;
    assert!(!kept.unreachable().await);
    kept.close().await;
}

/// The server follows the network chosen: it stops as the network goes, and
/// serves again as it comes back.
#[tokio::test(flavor = "multi_thread")]
async fn the_server_follows_its_network() {
    let network = TestNetwork::new();
    let mut kept = Kept::serving(&network).await;
    network.listed.lock().unwrap().clear();
    kept.keeping.networks_changed();
    kept.shows(|now| now.status == ServingStatus::NotRunning(NotRunning::NoNetwork)).await;

    kept.keeping.set_network(ServedNetwork::Interface("lo0".into())).await.unwrap();
    let gone = NotRunning::NetworkGone { interface: "lo0".into() };
    let shown = kept.shows(|now| now.status == ServingStatus::NotRunning(gone.clone())).await;
    assert_eq!(shown.networks, [NetworkChoice { interface: "lo0".into(), address: None }]);

    network.listed.lock().unwrap().push(loopback());
    kept.keeping.networks_changed();
    kept.shows(running).await;
    kept.close().await;
}

/// The external address follows the port while it names none, and text that is
/// no address changes nothing.
#[tokio::test(flavor = "multi_thread")]
async fn an_external_address_without_a_port_has_the_servers() {
    let network = TestNetwork::new();
    let mut kept = Kept::serving(&network).await;
    let external = |now: &KeptHere| match &now.status {
        ServingStatus::Running { external, .. } => external.clone(),
        ServingStatus::NotRunning(_) => None,
    };
    kept.keeping.set_external(" music.example.com ").await.unwrap();
    let wanted = Some(format!("music.example.com:{}", kept.port));
    kept.shows(|now| external(now) == wanted).await;

    assert!(matches!(
        kept.keeping.set_external("not an address").await,
        Err(ServingPreferencesError::NotAnAddress(_))
    ));
    let port = free_port();
    kept.keeping.set_port(port).await.unwrap();
    let wanted = Some(format!("music.example.com:{port}"));
    kept.shows(|now| external(now) == wanted).await;

    kept.keeping.set_external("[2001:db8::5]:4700").await.unwrap();
    kept.shows(|now| external(now).as_deref() == Some("[2001:db8::5]:4700")).await;
    kept.keeping.set_external("").await.unwrap();
    kept.shows(|now| running(now) && external(now).is_none()).await;
    kept.close().await;
}
