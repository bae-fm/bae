//! A library that a computer keeps, as the Settings shots draw it: on the computer that keeps it,
//! and on another.

use std::time::Duration;

use bae_gpui_bae_kit::{
    BridgeCloudHome, BridgeComputerRoute, BridgeConnectAddress, BridgeDiscovery,
    BridgeFirewallBlock, BridgeKeptHere, BridgeKeptLibrary, BridgeMemberAccess, BridgeMessage,
    BridgeMessageArg, BridgeNetworkChoice, BridgeNotServing, BridgeRecordedStorage,
    BridgeServedNetwork, BridgeServing, BridgeStorageLocation, BridgeSyncCause, BridgeSyncFix,
    BridgeSyncShown, BridgeSyncStatusSnapshot, BridgeSyncTone,
};
use bae_gpui_fake_core::{fake_now, sync_shown, with_storage, FakeBridgeHost, FakeLibrary};

/// The interfaces that the fake computer names "Wi-Fi" and "Tailscale".
const WIFI: &str = "wlan0";
const TAILSCALE: &str = "tailscale0";

/// The computer that keeps the library where this one does not.
pub const COMPUTER: &str = "Ana’s Mac";

fn recorded(computer: Option<&str>) -> BridgeRecordedStorage {
    BridgeRecordedStorage {
        location: Some(BridgeStorageLocation::OwnComputer { computer: computer.map(Into::into) }),
        access: Some(BridgeMemberAccess::KeepingComputer),
    }
}

/// `library`, which `computer` keeps, or this computer with no name.
pub fn keep_on(computer: Option<&str>, library: &mut FakeLibrary) {
    library.seed = Ok(with_storage(recorded(computer)));
}

/// "Home music", which `computer` keeps, or this computer with no name.
pub fn library(computer: Option<&str>) -> FakeLibrary {
    let mut library = FakeLibrary::new("library-1");
    library.library.name = Some("Home music".into());
    keep_on(computer, &mut library);
    library.sync_shown = sync_shown("core.sync.synced", BridgeSyncTone::Success);
    library
}

/// Wi-Fi's address, at which devices connect.
pub fn wifi() -> BridgeConnectAddress {
    BridgeConnectAddress { address: "192.168.1.20:4610".into(), interface: WIFI.into() }
}

/// Tailscale's address, at which devices connect.
pub fn tailscale() -> BridgeConnectAddress {
    BridgeConnectAddress { address: "100.64.0.3:4610".into(), interface: TAILSCALE.into() }
}

/// A library that this computer serves on each network, at Wi-Fi's address, with an address for
/// devices away from home.
pub fn served() -> BridgeKeptHere {
    let network = |interface: &str, address: &str| BridgeNetworkChoice {
        interface: interface.into(),
        address: Some(address.into()),
    };
    BridgeKeptHere {
        network: BridgeServedNetwork::Every,
        port: 4610,
        external: Some("music.example.com".into()),
        networks: Some(vec![network(WIFI, "192.168.1.20"), network(TAILSCALE, "100.64.0.3")]),
        serving: BridgeServing::Running { addresses: vec![wifi()], firewall: None },
        discovery: BridgeDiscovery::Announced,
    }
}

/// [`served`], with the firewall blocking bae on `block`. Core gives the addresses on the other
/// networks.
pub fn blocked(block: BridgeFirewallBlock) -> BridgeKeptHere {
    let mut addresses = vec![wifi(), tailscale()];
    addresses.retain(|address| match &block {
        BridgeFirewallBlock::EveryNetwork => false,
        BridgeFirewallBlock::SomeNetworks { interfaces } => {
            !interfaces.contains(&address.interface)
        }
    });
    let serving = BridgeServing::Running { addresses, firewall: Some(block) };
    BridgeKeptHere { serving, ..served() }
}

/// A firewall that blocks bae on Wi-Fi alone.
pub fn wifi_blocked() -> BridgeFirewallBlock {
    BridgeFirewallBlock::SomeNetworks { interfaces: vec![WIFI.into()] }
}

/// [`served`], which listens for no device because of `reason`.
pub fn not_serving(reason: BridgeNotServing) -> BridgeKeptHere {
    BridgeKeptHere { serving: BridgeServing::NotRunning { reason }, ..served() }
}

/// A library served on Wi-Fi, which this computer left.
pub fn wifi_gone() -> BridgeKeptHere {
    let mut kept = not_serving(BridgeNotServing::NetworkGone { interface: WIFI.into() });
    kept.network = BridgeServedNetwork::Interface { interface: WIFI.into() };
    let networks = kept.networks.as_mut().expect("the networks were read");
    networks[0].address = None;
    kept
}

/// The computer that keeps `kept`.
pub fn kept_here(kept: BridgeKeptHere) -> FakeBridgeHost {
    let mut library = library(None);
    let blocked = BridgeFirewallBlock::EveryNetwork;
    let unreachable = match &kept.serving {
        BridgeServing::Running { firewall, .. } => firewall.as_ref() == Some(&blocked),
        BridgeServing::NotRunning { .. } => true,
    };
    if unreachable {
        library.sync_shown = BridgeSyncShown {
            cause: Some(BridgeSyncCause::NotReachable),
            ..sync_shown("core.sync.status.not_reachable", BridgeSyncTone::Warning)
        };
    }
    library.kept.publish(BridgeKeptLibrary::Here { kept });
    FakeBridgeHost::with_library(library)
}

/// What sync says of a library that `computer` keeps, or this one with no name, once it synced.
pub fn synced(computer: Option<&str>) -> BridgeSyncStatusSnapshot {
    let cloud_home = match computer {
        Some(computer) => BridgeCloudHome::KeptOn {
            computer: computer.into(),
            route: Some(BridgeComputerRoute::LocalNetwork),
        },
        None => BridgeCloudHome::KeptHere,
    };
    BridgeSyncStatusSnapshot {
        shown: sync_shown("core.sync.synced", BridgeSyncTone::Success),
        setup_running: false,
        cloud_home,
        undone_setup: None,
    }
}

/// A computer of a library that [`COMPUTER`] keeps and that it reaches at home.
pub fn kept_on() -> FakeBridgeHost {
    FakeBridgeHost::with_library(library(Some(COMPUTER)))
}

/// What sync says while [`COMPUTER`] does not answer: since 2:14 PM, where it is 10:13 PM.
pub fn no_answer() -> BridgeSyncShown {
    let waiting = BridgeMessage {
        key: "core.sync.status.waiting_for_computer".into(),
        args: vec![BridgeMessageArg::new("computer", COMPUTER.into())],
    };
    BridgeSyncShown {
        status: waiting.clone(),
        short_status: waiting,
        cause: Some(BridgeSyncCause::ComputerNotReached {
            computer: COMPUTER.into(),
            since: Some(fake_now() - Duration::from_secs(7 * 60 * 60 + 59 * 60)),
            unsent_changes: false,
        }),
        fix: Some(BridgeSyncFix::RetryNow),
        last_synced: Some(fake_now() - Duration::from_secs(8 * 60 * 60)),
        ..sync_shown("core.sync.status.waiting_for_computer", BridgeSyncTone::Neutral)
    }
}

/// [`kept_on`] while the computer does not answer.
pub fn kept_on_no_answer() -> FakeBridgeHost {
    let mut library = library(Some(COMPUTER));
    library.sync_shown = no_answer();
    FakeBridgeHost::with_library(library)
}
