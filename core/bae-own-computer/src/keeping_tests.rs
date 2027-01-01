//! A library that this computer keeps, served on loopback.

use std::net::{Ipv4Addr, TcpListener};
use std::sync::Mutex;

use super::*;
use crate::serving::{FirewallBlock, ServedAddress};
use crate::test_fixtures::{lister, loopback, machine};
use bae_local_discovery::{Interfaces, MdnsPort, Transport};
use bae_networks::firewall::{
    FirewallError, FirewallProfile, IncomingRule, LocalAddresses, LocalPorts, ProfilePolicy,
    RuleAction,
};
use bae_networks::{Firewall, NetworkAddress};
use bae_store::test_fixtures::temp_db;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;
use bae_util::test_ports::ReservedPort;

/// The one network of these tests: loopback, as an interface that the test
/// takes away and brings back, with mDNS on a port of the test's own, and with
/// the firewall that the test sets. Each of its pauses lasts until the test ends
/// it.
pub(crate) struct TestNetwork {
    mdns: std::net::UdpSocket,
    listed: Arc<Mutex<Vec<NetworkAddress>>>,
    firewall: Arc<Mutex<Option<Firewall>>>,
    paused: Arc<Notify>,
    pause_over: Arc<Notify>,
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
        Self {
            mdns,
            listed: Arc::new(Mutex::new(vec![loopback()])),
            firewall: Arc::new(Mutex::new(Some(firewall()))),
            paused: Arc::default(),
            pause_over: Arc::default(),
        }
    }

    pub(crate) fn local_network(&self) -> LocalNetwork {
        LocalNetwork::over(Some(self.transport()), Diagnostics::noop(), None)
    }

    pub(crate) fn transport(&self) -> Transport {
        let port = MdnsPort(self.mdns.local_addr().unwrap().port());
        Transport { port, interfaces: Interfaces::At(vec![Ipv4Addr::LOCALHOST]) }
    }

    /// Reads the firewall as the test last set it, and fails where it set none.
    fn firewall_reader(&self) -> Arc<FirewallReader> {
        let firewall = self.firewall.clone();
        Arc::new(move || {
            firewall.lock().unwrap().clone().ok_or_else(|| {
                FirewallError(std::io::Error::other("the firewall does not answer").into())
            })
        })
    }

    /// The computer on this network.
    fn machine(&self) -> Machine {
        let (paused, pause_over) = (self.paused.clone(), self.pause_over.clone());
        Machine {
            networks: lister(self.listed.clone()),
            firewall: Some(self.firewall_reader()),
            pause: Arc::new(move || {
                let (paused, pause_over) = (paused.clone(), pause_over.clone());
                Box::pin(async move {
                    paused.notify_one();
                    pause_over.notified().await;
                })
            }),
        }
    }

    /// Bae has looked and waits for its next look.
    async fn pauses(&self) {
        let paused = tokio::time::timeout(HANG_GUARD, self.paused.notified()).await;
        paused.expect("bae goes on looking at the firewall");
    }

    fn set_firewall(&self, firewall: Option<Firewall>) {
        *self.firewall.lock().unwrap() = firewall;
    }
}

/// A firewall that lets devices in on home networks, as loopback is here, and
/// blocks the public ones.
fn firewall() -> Firewall {
    let policy = ProfilePolicy::Rules { default: RuleAction::Block };
    let home = FirewallProfile::Private;
    Firewall {
        program: "/Applications/bae".into(),
        domain: policy,
        private: policy,
        public: policy,
        networks: [("lo0".to_string(), home)].into(),
        kinds: Default::default(),
        rules: vec![IncomingRule {
            action: RuleAction::Allow,
            profiles: vec![home],
            program: Some("/Applications/bae".into()),
            ports: LocalPorts::Every,
            addresses: LocalAddresses::Every,
            interfaces: None,
            kinds: None,
            narrowed: false,
        }],
    }
}

/// [`firewall`] before the person allowed bae through it.
fn closed_firewall() -> Firewall {
    Firewall { rules: Vec::new(), ..firewall() }
}

/// An open library with its [`Keeping`].
pub(crate) struct Kept {
    store: Store,
    pub(crate) keeping: Keeping,
    pub(crate) key: coven::ComputerKey,
    port: ReservedPort,
    shown: KeptLibraryWatch,
    _directory: TestFolder,
}

/// A library kept nowhere yet, whose person chose a port of the test's own
/// before it is set up, so that tests run side by side.
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
async fn library(network: &TestNetwork) -> (Store, SyncStatus, Keeping, TestFolder, ReservedPort) {
    let (store, directory) = temp_db(bae_sync_status::test_fixtures::TEST_SCHEMA).await;
    let sync_status = bae_sync_status::test_fixtures::test_sync_status(&store);
    let path = directory.path().join("serving.json");
    let port = ReservedPort::reserve();
    PreferencesFile::new(path.clone(), Diagnostics::noop())
        .write(ServingPreferences { port: port.number(), ..ServingPreferences::default() })
        .await
        .unwrap();
    let keeping = Keeping::start(
        store.clone(),
        sync_status.clone(),
        path,
        network.machine(),
        network.local_network(),
        false,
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
        Self::of(store, keeping, port, directory).await
    }

    /// The library of `store`, which this computer has come to keep.
    async fn of(store: Store, keeping: Keeping, port: ReservedPort, directory: TestFolder) -> Self {
        let Some(coven::StorageConfig::OwnComputer { key, .. }) =
            store.storage_config().await.unwrap()
        else {
            panic!("this computer keeps the library");
        };
        let shown = keeping.watch();
        Self { store, keeping, key, port, shown, _directory: directory }
    }

    pub(crate) fn address(&self) -> String {
        format!("127.0.0.1:{}", self.port.number())
    }

    /// Wait until the page shows what `wanted` accepts.
    async fn shows(&mut self, wanted: impl Fn(&KeptHere) -> bool) -> KeptHere {
        tokio::time::timeout(HANG_GUARD, async {
            loop {
                let shown = self.shown.next().await.expect("the library is open").unwrap();
                if let KeptLibrary::Here(shown) = shown {
                    if wanted(&shown) {
                        return shown;
                    }
                }
            }
        })
        .await
        .expect("the page never showed it")
    }

    /// Take the computer off `network`, which hears it leave.
    pub(crate) async fn leaves(&mut self, network: &TestNetwork) {
        network.listed.lock().unwrap().clear();
        self.keeping.networks_changed();
        self.shows(|now| now.status == ServingStatus::NotRunning(NotRunning::NoNetwork)).await;
    }

    /// Bring the computer back to `network`, where it announces itself.
    pub(crate) async fn comes_back(&mut self, network: &TestNetwork) {
        network.listed.lock().unwrap().push(loopback());
        self.keeping.networks_changed();
        self.shows(running).await;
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

/// Setup ends with devices able to connect, and a code made from then on says
/// where.
#[tokio::test(flavor = "multi_thread")]
async fn setup_ends_with_the_library_served() {
    let network = TestNetwork::new();
    let (store, _, keeping, directory, port) = library(&network).await;
    let mut shown = keeping.watch();
    assert_eq!(shown.next().await.unwrap().unwrap(), KeptLibrary::Elsewhere);

    let location = keeping.keep_library(&|_| ()).await.unwrap();

    assert!(matches!(location, coven::StorageConfig::OwnComputer { .. }), "{location:?}");
    let code = store.generate_restore_code().await.unwrap();
    let coven::CodeInfo::Restore(code) = coven::decode_code_info(&code).unwrap() else {
        panic!("the library's code restores it");
    };
    let port = port.number();
    let coven::StorageConfig::OwnComputer { addresses: Some(addresses), .. } = code.location else {
        panic!("the code has the computer's addresses");
    };
    assert_eq!(addresses.local()[0].to_string(), format!("127.0.0.1:{port}"));
    let KeptLibrary::Here(kept) = shown.next().await.unwrap().unwrap() else {
        panic!("this computer keeps the library");
    };
    assert_eq!(
        kept.status,
        ServingStatus::Running {
            addresses: vec![ServedAddress {
                address: format!("127.0.0.1:{port}"),
                interface: "lo0".into(),
                blocked: false,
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
    let chosen = NetworkChoice { interface: "lo0".into(), address: None };
    assert_eq!(shown.networks, Some(vec![chosen]));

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
    let wanted = Some(format!("music.example.com:{}", kept.port.number()));
    kept.shows(|now| external(now) == wanted).await;

    assert!(matches!(
        kept.keeping.set_external("not an address").await,
        Err(ServingPreferencesError::NotAnAddress(_))
    ));
    let port = ReservedPort::reserve();
    kept.keeping.set_port(port.number()).await.unwrap();
    let wanted = Some(format!("music.example.com:{}", port.number()));
    kept.shows(|now| external(now) == wanted).await;

    kept.keeping.set_external("[2001:db8::5]:4700").await.unwrap();
    kept.shows(|now| external(now).as_deref() == Some("[2001:db8::5]:4700")).await;
    kept.keeping.set_external("").await.unwrap();
    kept.shows(|now| running(now) && external(now).is_none()).await;
    kept.close().await;
}

fn firewall_of(kept: &KeptHere) -> Option<FirewallBlock> {
    match &kept.status {
        ServingStatus::Running { .. } => kept.status.firewall_block(),
        ServingStatus::NotRunning(reason) => panic!("the library is served: {reason:?}"),
    }
}

/// The interfaces of the addresses that devices can connect at.
fn open_on(kept: &KeptHere) -> Vec<&str> {
    kept.status.open_addresses().map(|address| address.interface.as_str()).collect()
}

/// A firewall that lets no device in is a fact beside a server that goes on
/// listening and announcing. The person's answer ends it, with no window of bae
/// becoming active.
#[tokio::test(flavor = "multi_thread")]
async fn a_firewall_that_blocks_bae_is_read_until_it_lets_devices_in() {
    let network = TestNetwork::new();
    network.set_firewall(Some(closed_firewall()));
    let mut kept = Kept::serving(&network).await;
    let shown = kept.shows(running).await;
    assert_eq!(firewall_of(&shown), Some(FirewallBlock::EveryNetwork));
    assert!(open_on(&shown).is_empty());
    assert_eq!(shown.discovery, Discovery::Announced);
    assert!(kept.unreachable().await);
    let serving = kept.store.serving().expect("bae listens behind the firewall");

    network.set_firewall(Some(firewall()));
    network.pause_over.notify_one();
    let shown = kept.shows(|now| firewall_of(now).is_none()).await;
    assert_eq!(shown.discovery, Discovery::Announced);
    assert!(!kept.unreachable().await);
    assert_eq!(kept.store.serving().map(|now| now.listening), Some(serving.listening));
    kept.close().await;
}

/// A new network may be of a kind that the firewall blocks. The computer that
/// is on one of each says which, and devices can still connect.
#[tokio::test(flavor = "multi_thread")]
async fn the_firewall_is_read_for_the_networks_that_the_computer_is_on() {
    let network = TestNetwork::new();
    let mut kept = Kept::serving(&network).await;
    assert_eq!(firewall_of(&kept.shows(running).await), None);
    let vpn = NetworkAddress { interface: "utun3".into(), ..loopback() };

    *network.listed.lock().unwrap() = vec![loopback(), vpn.clone()];
    kept.keeping.networks_changed();
    let shown = kept.shows(|now| firewall_of(now).is_some()).await;
    let interfaces = vec!["utun3".to_string()];
    assert_eq!(firewall_of(&shown), Some(FirewallBlock::SomeNetworks { interfaces }));
    assert_eq!(open_on(&shown), ["lo0"]);
    assert!(!kept.unreachable().await);

    *network.listed.lock().unwrap() = vec![vpn];
    kept.keeping.networks_changed();
    kept.shows(|now| firewall_of(now) == Some(FirewallBlock::EveryNetwork)).await;
    assert!(kept.unreachable().await);

    *network.listed.lock().unwrap() = vec![loopback()];
    kept.keeping.networks_changed();
    kept.shows(|now| firewall_of(now).is_none()).await;
    assert!(!kept.unreachable().await);
    kept.close().await;
}

/// The Sync page asks as it opens, and a firewall that gives no answer is not
/// one that blocks.
#[tokio::test(flavor = "multi_thread")]
async fn a_firewall_is_read_as_the_person_looks_and_says_nothing_when_it_fails() {
    let network = TestNetwork::new();
    network.set_firewall(None);
    let mut kept = Kept::serving(&network).await;
    assert_eq!(firewall_of(&kept.shows(running).await), None);
    assert!(!kept.unreachable().await);

    network.set_firewall(Some(closed_firewall()));
    kept.keeping.check_firewall();
    kept.shows(|now| firewall_of(now).is_some()).await;
    kept.close().await;
}

/// A read that fails changes nothing of a block that bae found, and bae goes on
/// looking for its end.
#[tokio::test(flavor = "multi_thread")]
async fn a_read_that_fails_leaves_the_block_that_was_found() {
    let network = TestNetwork::new();
    network.set_firewall(Some(closed_firewall()));
    let mut kept = Kept::serving(&network).await;
    let blocked = kept.shows(running).await;
    assert_eq!(firewall_of(&blocked), Some(FirewallBlock::EveryNetwork));

    network.pauses().await;
    network.set_firewall(None);
    network.pause_over.notify_one();
    network.pauses().await;
    let now = kept.keeping.watch().next().await.unwrap().unwrap();
    assert_eq!(now, KeptLibrary::Here(blocked));
    assert!(kept.unreachable().await);

    network.set_firewall(Some(firewall()));
    network.pause_over.notify_one();
    kept.shows(|now| firewall_of(now).is_none()).await;
    assert!(!kept.unreachable().await);
    kept.close().await;
}

/// What the firewall answered for other networks says nothing of the ones now,
/// and bae goes on looking until it knows.
#[tokio::test(flavor = "multi_thread")]
async fn a_read_that_fails_on_a_new_network_says_nothing_until_one_answers() {
    let network = TestNetwork::new();
    network.set_firewall(Some(closed_firewall()));
    let mut kept = Kept::serving(&network).await;
    kept.shows(|now| firewall_of(now).is_some()).await;

    network.set_firewall(None);
    let vpn = NetworkAddress { interface: "utun3".into(), ..loopback() };
    *network.listed.lock().unwrap() = vec![vpn];
    kept.keeping.networks_changed();
    kept.shows(|now| open_on(now) == ["utun3"]).await;
    assert!(!kept.unreachable().await);

    network.set_firewall(Some(closed_firewall()));
    network.pause_over.notify_one();
    kept.shows(|now| firewall_of(now).is_some()).await;
    assert!(kept.unreachable().await);
    kept.close().await;
}

/// What the library says of whether it is kept here, as the test sends it.
struct Reads(tokio::sync::mpsc::UnboundedReceiver<Result<Option<KeepingHere>, DbError>>);

impl LiveSource<Option<KeepingHere>> for Reads {
    fn next(&mut self) -> NextValue<'_, Option<KeepingHere>> {
        Box::pin(self.0.recv())
    }
}

impl IntoLiveSource<Option<KeepingHere>> for Reads {
    fn into_live_source(
        self,
        _bugs: BugSinkRef,
        _undelivered: UndeliveredChanges,
    ) -> (Box<dyn LiveSource<Option<KeepingHere>>>, Option<ReadDelivery>) {
        (Box::new(self), None)
    }
}

/// A library whose first read of where it is kept fails still opens, says that
/// bae does not know, and goes on once a read succeeds.
#[tokio::test(flavor = "multi_thread")]
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
async fn a_library_opens_when_bae_cannot_read_where_it_is_kept() {
    let (store, directory) = temp_db(bae_sync_status::test_fixtures::TEST_SCHEMA).await;
    let (reads, heard) = tokio::sync::mpsc::unbounded_channel();
    reads.send(Err(std::io::Error::other("the read broke").into())).unwrap();
    let starting = Keeping::start_following(
        Reads(heard),
        store.clone(),
        bae_sync_status::test_fixtures::test_sync_status(&store),
        directory.join("serving.json"),
        machine(lister(Arc::new(Mutex::new(vec![loopback()])))),
        TestNetwork::new().local_network(),
        false,
        tokio::runtime::Handle::current(),
        Diagnostics::noop(),
    );
    let keeping = tokio::time::timeout(HANG_GUARD, starting).await.expect("the library opens");
    let mut shown = keeping.watch();
    let KeptLibrary::Unknown { detail } = shown.next().await.unwrap().unwrap() else {
        panic!("bae could not read where the library is kept");
    };
    assert!(detail.contains("the read broke"), "{detail}");

    reads.send(Ok(None)).unwrap();
    assert_eq!(shown.next().await.unwrap().unwrap(), KeptLibrary::Elsewhere);
    keeping.shutdown().await;
    store.close().await.unwrap();
}

/// A bug that ends the server's task leaves the page saying that the computer
/// keeps the library and does not serve it.
#[tokio::test(flavor = "multi_thread")]
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
async fn a_bug_in_serving_says_that_no_device_can_connect() {
    let (store, directory) = temp_db(bae_sync_status::test_fixtures::TEST_SCHEMA).await;
    let keeping = Keeping::start(
        store.clone(),
        bae_sync_status::test_fixtures::test_sync_status(&store),
        directory.join("serving.json"),
        machine(Arc::new(|| panic!("the networks broke"))),
        TestNetwork::new().local_network(),
        false,
        tokio::runtime::Handle::current(),
        Diagnostics::noop(),
    )
    .await;
    keeping.keep_library(&|_| ()).await.unwrap();

    let mut kept = Kept::of(store, keeping, ReservedPort::reserve(), directory).await;
    let failed = |now: &KeptHere| {
        matches!(&now.status, ServingStatus::NotRunning(NotRunning::Failed { detail })
            if detail.contains("the networks broke"))
    };
    let shown = kept.shows(failed).await;
    assert_eq!((shown.networks, shown.discovery), (None, Discovery::Nowhere));
    kept.close().await;
}

/// A sync status that could not be written says something else than the page, so
/// bae writes it again until it agrees.
#[tokio::test(flavor = "multi_thread")]
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
async fn a_sync_status_that_was_not_written_is_written_again() {
    let network = TestNetwork::new();
    let kept = Kept::serving(&network).await;
    let here = KeepingHere { key: kept.key, name: "Ana's computer".into() };
    kept.close().await;

    let (closed, _closed_directory) = temp_db(bae_sync_status::test_fixtures::TEST_SCHEMA).await;
    let unwritable = bae_sync_status::test_fixtures::test_sync_status(&closed);
    closed.close().await.unwrap();
    let (store, directory) = temp_db(bae_sync_status::test_fixtures::TEST_SCHEMA).await;
    let (reads, heard) = tokio::sync::mpsc::unbounded_channel();
    reads.send(Ok(Some(here))).unwrap();
    let (paused, mut pauses) = tokio::sync::mpsc::unbounded_channel();
    let pause_over = network.pause_over.clone();
    let on_no_network = Machine {
        pause: Arc::new(move || {
            let (paused, pause_over) = (paused.clone(), pause_over.clone());
            Box::pin(async move {
                paused.send(()).expect("the test counts the pauses");
                pause_over.notified().await;
            })
        }),
        ..machine(lister(Arc::default()))
    };
    let keeping = Keeping::start_following(
        Reads(heard),
        store.clone(),
        unwritable,
        directory.path().join("serving.json"),
        on_no_network,
        network.local_network(),
        false,
        tokio::runtime::Handle::current(),
        Diagnostics::noop(),
    )
    .await;

    for _ in 0..2 {
        let paused = tokio::time::timeout(HANG_GUARD, pauses.recv()).await;
        paused.expect("bae waits to write the sync status again");
        network.pause_over.notify_one();
    }
    keeping.shutdown().await;
    store.close().await.unwrap();
}
