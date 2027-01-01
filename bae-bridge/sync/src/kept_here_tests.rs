//! A library that this computer comes to keep, as the apps set it up and serve
//! it.

use bae_app_base::test_libraries::kept_computer::KeepingComputer;
use bae_bridge_shared::{BridgeStorageLocation, OperationRuntime};
use bae_own_computer::{Keeping, KeptHere, KeptLibrary, ServedNetwork, ServingStatus};
use bae_store::live_query::LiveSource as _;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_ports::ReservedPort;

use crate::{BridgeExternalAddressOutcome, BridgeServedNetwork, BridgeSync};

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

    let run = sync.new_storage_setup_run();
    let location = sync.clone().keep_library_here(Some(run.clone())).await.unwrap();
    assert_eq!(location, BridgeStorageLocation::OwnComputer { computer: None });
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
    sync.set_served_network(network).await.unwrap();
    let chosen = ServedNetwork::Interface("lo0".into());
    kept(&computer.keeping, |now| now.preferences.network == chosen).await;

    computer.keeping.shutdown().await;
    services.close().await.unwrap();
}
