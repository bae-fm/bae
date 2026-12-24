//! Libraries whose Subsonic pane shots draw.

use bae_gpui_bae_kit::{
    BridgeNetworkChoice, BridgeNotRunningTone, BridgeServedAddress, BridgeSubsonicNetwork,
    BridgeSubsonicNotRunning, BridgeSubsonicStatus, BridgeSubsonicView,
};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};

const WIFI: (&str, &str) = ("wlan0", "192.168.1.20");
const VPN: (&str, &str) = ("tailscale0", "100.64.0.3");

/// A device with a Wi-Fi and a VPN, whose Subsonic server is as given. A server with a sign-in
/// has the username "mara" and a saved password.
fn library_of(
    enabled: bool,
    signed_in: bool,
    network: BridgeSubsonicNetwork,
    status: BridgeSubsonicStatus,
    wifi_address: Option<&str>,
) -> FakeBridgeHost {
    let mut library = FakeLibrary::new("library-1");
    let config = library.config.as_mut().expect("the fake library has a config");
    config.subsonic.enabled = enabled;
    config.subsonic.port = 4533;
    config.subsonic.network = network;
    if signed_in {
        config.subsonic.username = "mara".into();
    }
    let choice = |interface: &str, address: Option<&str>| BridgeNetworkChoice {
        interface: interface.into(),
        address: address.map(str::to_owned),
    };
    library.servers.publish_subsonic(BridgeSubsonicView {
        status,
        networks: vec![choice(WIFI.0, wifi_address), choice(VPN.0, Some(VPN.1))],
        password_saved: signed_in,
    });
    FakeBridgeHost::with_library(library)
}

fn on_wifi() -> BridgeSubsonicNetwork {
    BridgeSubsonicNetwork::Interface { interface: WIFI.0.into() }
}

fn address((interface, host): (&str, &str)) -> BridgeServedAddress {
    BridgeServedAddress { url: format!("http://{host}:4533"), interface: Some(interface.into()) }
}

/// A server that is on over Wi-Fi and not running because of `causes`.
fn not_running(
    signed_in: bool,
    causes: Vec<BridgeSubsonicNotRunning>,
    tone: BridgeNotRunningTone,
    wifi_address: Option<&str>,
) -> FakeBridgeHost {
    let status = BridgeSubsonicStatus::NotRunning { causes, tone };
    library_of(true, signed_in, on_wifi(), status, wifi_address)
}

pub fn off() -> FakeBridgeHost {
    let network = BridgeSubsonicNetwork::ThisMachine;
    library_of(false, false, network, BridgeSubsonicStatus::Off, Some(WIFI.1))
}

pub fn running() -> FakeBridgeHost {
    let status = BridgeSubsonicStatus::Running { addresses: vec![address(WIFI)] };
    library_of(true, true, on_wifi(), status, Some(WIFI.1))
}

pub fn every_network() -> FakeBridgeHost {
    let status = BridgeSubsonicStatus::Running { addresses: vec![address(WIFI), address(VPN)] };
    library_of(true, true, BridgeSubsonicNetwork::Every, status, Some(WIFI.1))
}

pub fn network_gone() -> FakeBridgeHost {
    let causes = vec![BridgeSubsonicNotRunning::NetworkGone { interface: WIFI.0.into() }];
    not_running(true, causes, BridgeNotRunningTone::Warning, None)
}

pub fn no_sign_in() -> FakeBridgeHost {
    let causes =
        vec![BridgeSubsonicNotRunning::MissingUsername, BridgeSubsonicNotRunning::MissingPassword];
    not_running(false, causes, BridgeNotRunningTone::Warning, Some(WIFI.1))
}

pub fn port_taken() -> FakeBridgeHost {
    let causes = vec![BridgeSubsonicNotRunning::PortTaken];
    not_running(true, causes, BridgeNotRunningTone::Warning, Some(WIFI.1))
}

pub fn start_failed() -> FakeBridgeHost {
    let causes = vec![BridgeSubsonicNotRunning::Failed { detail: "Permission denied".into() }];
    not_running(true, causes, BridgeNotRunningTone::Danger, Some(WIFI.1))
}
