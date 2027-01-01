//! A library that this computer comes to keep, as the apps set it up and serve
//! it.

use std::sync::Arc;

use bae_app_base::test_libraries::kept_computer::KeepingComputer;
use bae_bridge_shared::{BridgeStorageLocation, OperationRuntime};
use bae_own_computer::{
    Discovery, Keeping, KeptHere, KeptLibrary, NotRunning, ServedAddress, ServedNetwork,
    ServingPreferences, ServingStatus,
};
use bae_store::live_query::LiveSource as _;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_ports::ReservedPort;

use crate::{
    BridgeConnectAddress, BridgeDiscovery, BridgeExternalAddressOutcome, BridgeFirewallBlock,
    BridgeKeptLibrary, BridgeNotServing, BridgeServedNetwork, BridgeServing, BridgeSync,
    KeptLibrarySubscription,
};

/// How the computer keeps the library, once `wanted` accepts it.
async fn kept(keeping: &Keeping, wanted: impl Fn(&KeptHere) -> bool) -> KeptHere {
    let mut shown = keeping.watch();
    let next = async {
        loop {
            let now = shown.next().await.expect("the library is open").unwrap();
            if let KeptLibrary::Here(now) = now {
                if wanted(&now) {
                    return now;
                }
            }
        }
    };
    tokio::time::timeout(HANG_GUARD, next).await.expect("the computer serves the library so")
}

/// What the Sync page shows of the library, once `wanted` accepts it.
async fn on_the_page(
    page: &Arc<KeptLibrarySubscription>,
    wanted: impl Fn(&BridgeKeptLibrary) -> bool,
) -> BridgeKeptLibrary {
    let next = async {
        loop {
            let now = page.clone().next().await.unwrap();
            if wanted(&now) {
                return now;
            }
        }
    };
    tokio::time::timeout(HANG_GUARD, next).await.expect("the page shows it")
}

/// A computer that comes to keep the library serves it at once, and follows
/// the port and the external address the person sets. Text that is no address
/// is answered as that, and the address from before stays.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
async fn a_computer_keeps_the_library_and_serves_it_as_the_person_sets() {
    let computer = KeepingComputer::before_setup(
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
    )
    .await;
    let services =
        bae_app_base::test_libraries::start_services(&computer.device.library).await.unwrap();
    let operations = OperationRuntime::new(
        tokio::runtime::Handle::current(),
        bae_diagnostics::Diagnostics::noop(),
    )
    .with_changes(services.manager().undelivered_changes());
    let sync = BridgeSync::new(services.clone(), computer.keeping.clone(), operations);

    let page = sync.subscribe_kept_library();
    assert_eq!(page.clone().next().await.unwrap(), BridgeKeptLibrary::Elsewhere);

    let run = sync.new_storage_setup_run();
    let location = sync.clone().keep_library_here(Some(run.clone())).await.unwrap();
    assert_eq!(location, BridgeStorageLocation::KEPT_HERE);
    assert!(run.written().len() > 1, "{:?}", run.written());
    let here = kept(&computer.keeping, |_| true).await;
    assert!(matches!(here.status, ServingStatus::Running { external: None, .. }), "{here:?}");

    let reserved = ReservedPort::reserve();
    let port = reserved.number();
    sync.clone().set_serving_port(port).await.unwrap();
    let saved = sync.clone().set_external_address(" music.example.com ".into()).await.unwrap();
    assert_eq!(saved, BridgeExternalAddressOutcome::Saved);
    let refused = sync.clone().set_external_address("my house".into()).await.unwrap();
    assert_eq!(refused, BridgeExternalAddressOutcome::NotAnAddress);
    let away = format!("music.example.com:{port}");
    let here = kept(&computer.keeping, |now| {
        matches!(&now.status, ServingStatus::Running { external: Some(external), .. }
            if *external == away)
    })
    .await;
    assert_eq!(here.preferences.port, port);

    let network = BridgeServedNetwork::Interface { interface: "lo0".into() };
    sync.set_served_network(network.clone()).await.unwrap();
    let chosen = ServedNetwork::Interface("lo0".into());
    kept(&computer.keeping, |now| now.preferences.network == chosen).await;
    let shown = on_the_page(
        &page,
        |now| matches!(now, BridgeKeptLibrary::Here { kept } if kept.network == network),
    )
    .await;
    let BridgeKeptLibrary::Here { kept } = shown else { unreachable!("it was accepted") };
    assert_eq!((kept.port, kept.external.as_deref()), (port, Some("music.example.com")));

    computer.keeping.shutdown().await;
    services.close().await.unwrap();
}

/// The page says that bae could not find out where the library is, with what
/// was said of it.
#[test]
fn a_library_whose_place_is_unknown_says_why() {
    let unknown = KeptLibrary::Unknown { detail: "the read broke".into() };
    assert_eq!(
        BridgeKeptLibrary::from_core(unknown),
        BridgeKeptLibrary::Unknown { detail: "the read broke".into() }
    );
}

/// The page while no device can connect for `reason`, and bae could not read
/// this computer's networks.
fn not_serving(reason: NotRunning) -> crate::BridgeKeptHere {
    let here = KeptLibrary::Here(KeptHere {
        preferences: ServingPreferences::default(),
        networks: None,
        status: ServingStatus::NotRunning(reason),
        discovery: Discovery::NotAllowed,
    });
    let BridgeKeptLibrary::Here { kept } = BridgeKeptLibrary::from_core(here) else {
        panic!("this computer keeps the library");
    };
    kept
}

#[track_caller]
fn assert_shown(reason: NotRunning, shown: BridgeNotServing) {
    assert_eq!(not_serving(reason).serving, BridgeServing::NotRunning { reason: shown });
}

#[test]
fn another_app_has_the_port() {
    assert_shown(NotRunning::PortTaken, BridgeNotServing::PortTaken);
}

#[test]
fn the_chosen_network_is_gone() {
    assert_shown(
        NotRunning::NetworkGone { interface: "en7".into() },
        BridgeNotServing::NetworkGone { interface: "en7".into() },
    );
}

#[test]
fn the_computer_is_on_no_network() {
    assert_shown(NotRunning::NoNetwork, BridgeNotServing::NoNetwork);
}

#[test]
fn bae_could_not_listen() {
    assert_shown(
        NotRunning::Failed { detail: "no sockets".into() },
        BridgeNotServing::Failed { detail: "no sockets".into() },
    );
}

#[test]
fn networks_that_could_not_be_read_are_not_an_empty_list() {
    let kept = not_serving(NotRunning::NoNetwork);
    assert_eq!(kept.networks, None);
    assert_eq!(kept.discovery, BridgeDiscovery::NotAllowed);
}

/// The computer serves behind a firewall that blocks it on one of its networks.
/// The page names that network, and lists the address on the other.
#[test]
fn a_firewall_that_blocks_a_network_leaves_the_address_on_the_other() {
    let here = KeptLibrary::Here(KeptHere {
        preferences: ServingPreferences::default(),
        networks: None,
        status: ServingStatus::Running {
            addresses: vec![
                ServedAddress {
                    address: "192.168.1.20:4610".into(),
                    interface: "Wi-Fi".into(),
                    blocked: false,
                },
                ServedAddress {
                    address: "100.64.0.3:4610".into(),
                    interface: "Tailscale".into(),
                    blocked: true,
                },
            ],
            external: None,
        },
        discovery: Discovery::Announced,
    });
    let BridgeKeptLibrary::Here { kept } = BridgeKeptLibrary::from_core(here) else {
        panic!("this computer keeps the library");
    };
    assert_eq!(
        kept.serving,
        BridgeServing::Running {
            addresses: vec![BridgeConnectAddress {
                address: "192.168.1.20:4610".into(),
                interface: "Wi-Fi".into(),
            }],
            firewall: Some(BridgeFirewallBlock::SomeNetworks {
                interfaces: vec!["Tailscale".into()],
            }),
        }
    );
}
