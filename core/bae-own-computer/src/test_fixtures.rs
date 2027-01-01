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

/// The machine of a computer that keeps a library: the one network it is on, and
/// whether the library's builder has a relay.
#[derive(Clone)]
pub struct TestMachine {
    listed: Arc<Mutex<Vec<NetworkAddress>>>,
    has_relay: bool,
}

impl TestMachine {
    /// On loopback.
    pub fn new(has_relay: bool) -> Self {
        Self { listed: Arc::new(Mutex::new(vec![loopback()])), has_relay }
    }

    /// Be on a network whose address answers no device, which the computer's list
    /// of addresses names from the next [`Keeping::networks_changed`] on. The
    /// computer goes on listening, as its connection to the relay needs. No system
    /// connects to the broadcast address.
    pub fn move_away(&self) {
        let address = Ipv4Addr::BROADCAST;
        *self.listed.lock().unwrap() = vec![NetworkAddress { address, ..loopback() }];
    }
}

/// Serve the library of `store` on `machine` alone while this computer
/// keeps it, announced nowhere, by the preferences in the file at `preferences`.
/// `local_network` says when the app comes to the front.
/// A test that serves sets a port of its own, so that tests run side by side.
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
pub async fn keeping_on_loopback(
    store: Store,
    sync_status: SyncStatus,
    preferences: PathBuf,
    local_network: LocalNetwork,
    machine: &TestMachine,
) -> Keeping {
    Keeping::start(
        store,
        sync_status,
        preferences,
        self::machine(lister(machine.listed.clone())),
        local_network,
        machine.has_relay,
        tokio::runtime::Handle::current(),
        Diagnostics::noop(),
    )
    .await
}

/// The address that `keeping` serves on once it has the port `port`.
pub async fn served_at(keeping: &Keeping, port: u16) -> coven::ComputerAddress {
    served_on(keeping, Ipv4Addr::LOCALHOST, port).await
}

/// Wait until `keeping` names the address that answers nobody, after
/// [`TestMachine::move_away`].
pub async fn served_away(keeping: &Keeping, port: u16) {
    served_on(keeping, Ipv4Addr::BROADCAST, port).await;
}

async fn served_on(keeping: &Keeping, address: Ipv4Addr, port: u16) -> coven::ComputerAddress {
    let wanted = format!("{address}:{port}");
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

/// A phone's hardware, which makes the keys that coven's relay in the test's
/// process knows, and answers as a test has it.
pub struct TestPhone {
    hardware: Arc<coven::TestKey>,
}

impl TestPhone {
    /// A phone that attests and signs.
    pub fn new() -> Arc<Self> {
        Arc::new(Self { hardware: coven::TestKey::new() })
    }

    /// Answer so from here on.
    pub fn answer(&self, answers: coven::TestKeyAnswers) {
        self.hardware.answer(answers);
    }

    async fn lent(&self) -> Box<dyn coven::LentKey> {
        coven::VouchingKey::lend(self.hardware.as_ref()).await
    }
}

#[async_trait::async_trait]
impl crate::PhoneAttester for TestPhone {
    fn platform(&self) -> coven::PhonePlatform {
        coven::PhonePlatform::Apple
    }

    async fn attest(
        &self,
        made: Option<coven::PhoneId>,
        bytes: Vec<u8>,
    ) -> Result<crate::AttestedKey, crate::AttestError> {
        match self.lent().await.attest(&bytes).await {
            Ok(coven::Attestation { phone, platform: _, bytes }) => {
                Ok(crate::AttestedKey { key: phone, attestation: bytes })
            }
            Err(coven::VouchingKeyError::NoAnswer(source)) => {
                Err(crate::AttestError::NoAnswer { made, source })
            }
            Err(coven::VouchingKeyError::KeyGone) => Err(crate::AttestError::KeyGone),
            Err(coven::VouchingKeyError::CannotAttest) => Err(crate::AttestError::CannotAttest),
        }
    }

    async fn sign(
        &self,
        _key: coven::PhoneId,
        bytes: Vec<u8>,
    ) -> Result<Vec<u8>, crate::SignError> {
        self.lent().await.sign(&bytes).await.map_err(|error| match error {
            coven::VouchingKeyError::KeyGone => crate::SignError::KeyGone,
            error => crate::SignError::NoAnswer(Box::new(error)),
        })
    }
}
