use super::*;
use std::sync::{Arc, Mutex};

use crate::{NotRunningTone, ServedAddress, SubsonicStatus};
use bae_app_base::OpenLibrary;
use bae_networks::{ChosenNetwork, NetworkChoice, NetworkError};
use bae_util::server::ServerStatus;
use bae_util::test_files::TestFolder;
use bae_util::test_ports::ReservedPort;

async fn test_manager() -> (OpenLibrary, TestFolder) {
    let (library, temp) = bae_app_base::test_libraries::setup_test_library().await;
    let library = bae_app_base::test_libraries::start_services(&library)
        .await
        .expect("the test library's services start");
    (library, temp)
}

fn password_provider(password: Option<&str>) -> Arc<SubsonicPasswordProvider> {
    let password = password.map(str::to_string);
    Arc::new(move || {
        let password = password.clone();
        Box::pin(async move { Ok(password) })
    })
}

/// The machine's networks as a test sets them, which it changes as networks
/// come and go.
#[derive(Clone, Default)]
struct FakeNetworks(Arc<Mutex<Vec<NetworkAddress>>>);

impl FakeNetworks {
    fn set(&self, networks: &[(&str, [u8; 4])]) {
        *self.0.lock().unwrap() = networks
            .iter()
            .map(|(interface, octets)| NetworkAddress {
                interface: interface.to_string(),
                address: Ipv4Addr::from(*octets),
                point_to_point: false,
            })
            .collect();
    }

    fn lister(&self) -> Arc<NetworkLister> {
        let networks = self.0.clone();
        Arc::new(move || Ok(networks.lock().unwrap().clone()))
    }
}

/// The parts of `library` the server serves.
fn served(library: &OpenLibrary) -> SubsonicLibrary {
    SubsonicLibrary::new(
        library.store().clone(),
        library.records().clone(),
        library.files().clone(),
        library.track_streams().clone(),
    )
}

fn controller_on(
    library: &OpenLibrary,
    password: Option<&str>,
    networks: &FakeNetworks,
) -> SubsonicServerController {
    SubsonicServerController::new(
        served(library),
        password_provider(password),
        networks.lister(),
        Diagnostics::noop(),
    )
}

fn controller(library: &OpenLibrary, password: Option<&str>) -> SubsonicServerController {
    controller_on(library, password, &FakeNetworks::default())
}

fn config(port: u16, username: &str, network: ChosenNetwork) -> SubsonicConfig {
    SubsonicConfig { enabled: true, port: u32::from(port), username: username.to_string(), network }
}

/// An enabled config on this machine with the given port and username.
fn enabled_config(port: u16, username: &str) -> SubsonicConfig {
    config(port, username, ChosenNetwork::ThisMachine)
}

async fn status(controller: &SubsonicServerController) -> SubsonicStatus {
    controller.view().await.status
}

fn not_running(causes: &[NotRunning]) -> SubsonicStatus {
    SubsonicStatus::not_running(causes.to_vec())
}

/// A port that stays taken while the test keeps the listener.
fn taken_port() -> (std::net::TcpListener, u16) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    (listener, port)
}

/// The server has tried no port. Its own state shows a try, which the view
/// leaves out while something stands in the server's way.
async fn assert_never_tried(controller: &SubsonicServerController) {
    assert_eq!(controller.server.status().await, ServerStatus::Disabled);
}

/// Whether no server listens on `port`, which the test has reserved, so no
/// other program can have taken it.
fn port_is_free(port: u16) -> bool {
    std::net::TcpListener::bind(("127.0.0.1", port)).is_ok()
}

/// Whether a sign-in with these credentials is accepted by the server on
/// `port`, asked over a real connection.
async fn signs_in(port: u16, username: &str, password: &str) -> bool {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let token = crate::token(password, "abcdef");
    let mut connection = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let request = format!(
        "GET /rest/ping?u={username}&s=abcdef&t={token}&v=1.16.1&c=test&f=json HTTP/1.1\r\n\
         Host: localhost\r\nConnection: close\r\n\r\n"
    );
    connection.write_all(request.as_bytes()).await.unwrap();
    let mut response = String::new();
    connection.read_to_string(&mut response).await.unwrap();
    response.contains("\"status\":\"ok\"")
}

#[tokio::test]
async fn a_server_switched_off_is_off() {
    let (library, _temp) = test_manager().await;
    let controller = controller(&library, Some("s3cret"));
    controller.apply_config(SubsonicConfig::disabled_default()).await;
    assert_eq!(status(&controller).await, SubsonicStatus::Off);
}

#[tokio::test]
async fn settings_that_cant_be_read_stop_the_server_and_say_why() {
    let (library, _temp) = test_manager().await;
    let controller = controller(&library, Some("s3cret"));
    let reserved = ReservedPort::reserve();
    let port = reserved.number();
    controller.apply_config(enabled_config(port, "listener")).await;
    assert!(matches!(status(&controller).await, SubsonicStatus::Running { .. }));
    controller.settings_unreadable("the database is locked".to_string()).await;
    assert_eq!(
        status(&controller).await,
        not_running(&[NotRunning::Failed { detail: "the database is locked".to_string() }])
    );
    assert!(port_is_free(port));
}

#[tokio::test]
async fn a_server_with_a_username_and_password_runs_on_this_machine() {
    let (library, _temp) = test_manager().await;
    let controller = controller(&library, Some("s3cret"));
    let reserved = ReservedPort::reserve();
    let port = reserved.number();
    controller.apply_config(enabled_config(port, "listener")).await;
    assert_eq!(
        status(&controller).await,
        SubsonicStatus::Running {
            addresses: vec![ServedAddress {
                url: format!("http://localhost:{port}"),
                interface: None
            }],
        }
    );
    assert!(signs_in(port, "listener", "s3cret").await);
    controller.shutdown().await;
}

#[tokio::test]
async fn no_username_is_why_it_does_not_run() {
    let (library, _temp) = test_manager().await;
    let controller = controller(&library, Some("s3cret"));
    let (_taken, port) = taken_port();
    controller.apply_config(enabled_config(port, "")).await;
    assert_eq!(status(&controller).await, not_running(&[NotRunning::MissingUsername]));
    assert_never_tried(&controller).await;
}

#[tokio::test]
async fn no_password_is_why_it_does_not_run() {
    let (library, _temp) = test_manager().await;
    let controller = controller(&library, None);
    let (_taken, port) = taken_port();
    controller.apply_config(enabled_config(port, "listener")).await;
    assert_eq!(status(&controller).await, not_running(&[NotRunning::MissingPassword]));
    assert_never_tried(&controller).await;
}

#[tokio::test]
async fn an_empty_password_is_no_password() {
    let (library, _temp) = test_manager().await;
    let controller = controller(&library, Some(""));
    let (_taken, port) = taken_port();
    controller.apply_config(enabled_config(port, "listener")).await;
    let view = controller.view().await;
    assert_eq!(view.status, not_running(&[NotRunning::MissingPassword]));
    assert!(!view.password_saved);
    assert_never_tried(&controller).await;
}

#[tokio::test]
async fn both_missing_are_both_reported() {
    let (library, _temp) = test_manager().await;
    let controller = controller(&library, None);
    let (_taken, port) = taken_port();
    controller.apply_config(enabled_config(port, "")).await;
    assert_eq!(
        status(&controller).await,
        not_running(&[NotRunning::MissingUsername, NotRunning::MissingPassword])
    );
    assert_never_tried(&controller).await;
}

#[tokio::test]
async fn a_port_out_of_range_is_why_it_does_not_run() {
    let (library, _temp) = test_manager().await;
    let controller = controller(&library, Some("s3cret"));
    for port in [0, 65536, 70000] {
        controller.apply_config(SubsonicConfig { port, ..enabled_config(1, "listener") }).await;
        assert_eq!(
            status(&controller).await,
            not_running(&[NotRunning::PortOutOfRange]),
            "port {port}"
        );
    }
}

#[tokio::test]
async fn a_port_another_program_holds_is_why_it_does_not_run() {
    let (library, _temp) = test_manager().await;
    let controller = controller(&library, Some("s3cret"));
    let reserved = ReservedPort::reserve();
    let port = reserved.number();
    let held = std::net::TcpListener::bind(("127.0.0.1", port)).unwrap();
    controller.apply_config(enabled_config(port, "listener")).await;
    assert_eq!(status(&controller).await, not_running(&[NotRunning::PortTaken]));

    // Once the other program lets go, the server starts with no change to a
    // setting.
    drop(held);
    wait_until_running(&controller).await;
    controller.shutdown().await;
}

/// Wait for the server to run, for as long as a start that tries the port
/// again takes.
async fn wait_until_running(controller: &SubsonicServerController) {
    let mut watch = controller.watch();
    tokio::time::timeout(std::time::Duration::from_secs(20), async {
        while !matches!(
            watch.next().await.map(|view| view.status),
            Some(SubsonicStatus::Running { .. })
        ) {}
    })
    .await
    .expect("the server starts once its port is free");
}

#[tokio::test]
async fn a_server_switched_off_stops_trying_a_taken_port() {
    let (library, _temp) = test_manager().await;
    let controller = controller(&library, Some("s3cret"));
    let reserved = ReservedPort::reserve();
    let port = reserved.number();
    let held = std::net::TcpListener::bind(("127.0.0.1", port)).unwrap();
    controller.apply_config(enabled_config(port, "listener")).await;
    assert_eq!(status(&controller).await, not_running(&[NotRunning::PortTaken]));

    controller
        .apply_config(SubsonicConfig { enabled: false, ..enabled_config(port, "listener") })
        .await;
    drop(held);
    // Past the time of more than one try.
    tokio::time::pause();
    tokio::time::sleep(std::time::Duration::from_secs(5)).await;
    assert_eq!(status(&controller).await, SubsonicStatus::Off);
    assert!(port_is_free(port), "a server that is off must not take the port");
}

#[tokio::test]
async fn a_keyring_that_cannot_be_read_is_a_failure_with_its_detail() {
    let (library, _temp) = test_manager().await;
    let controller = SubsonicServerController::new(
        served(&library),
        Arc::new(|| Box::pin(async { Err("keyring is locked".to_string()) })),
        FakeNetworks::default().lister(),
        Diagnostics::noop(),
    );
    let (_taken, port) = taken_port();
    controller.apply_config(enabled_config(port, "listener")).await;
    assert_eq!(
        status(&controller).await,
        not_running(&[NotRunning::Failed { detail: "keyring is locked".to_string() }])
    );
    assert_never_tried(&controller).await;
}

/// A server that could not start for a reason of its own reads as danger; one
/// that waits on something the person can set reads as a warning.
#[tokio::test]
async fn only_a_failure_of_its_own_is_danger() {
    let (library, _temp) = test_manager().await;
    let broken = SubsonicServerController::new(
        served(&library),
        Arc::new(|| Box::pin(async { Err("keyring is locked".to_string()) })),
        FakeNetworks::default().lister(),
        Diagnostics::noop(),
    );
    let (_taken, port) = taken_port();
    broken.apply_config(enabled_config(port, "listener")).await;
    assert!(matches!(
        status(&broken).await,
        SubsonicStatus::NotRunning { tone: NotRunningTone::Danger, .. }
    ));

    let waiting = controller(&library, None);
    waiting.apply_config(enabled_config(port, "listener")).await;
    assert!(matches!(
        status(&waiting).await,
        SubsonicStatus::NotRunning { tone: NotRunningTone::Warning, .. }
    ));
    assert_never_tried(&broken).await;
    assert_never_tried(&waiting).await;
}

#[tokio::test]
async fn a_network_that_cannot_be_listed_is_a_failure_with_its_detail() {
    let (library, _temp) = test_manager().await;
    let controller = SubsonicServerController::new(
        served(&library),
        password_provider(Some("s3cret")),
        Arc::new(|| Err(NetworkError::Read(std::io::Error::other("the system refused")))),
        Diagnostics::noop(),
    );
    let (_taken, port) = taken_port();
    controller.apply_config(config(port, "listener", ChosenNetwork::Every)).await;
    assert_eq!(
        status(&controller).await,
        not_running(&[NotRunning::Failed {
            detail: "couldn't read this machine's network addresses: the system refused"
                .to_string()
        }])
    );
    assert_never_tried(&controller).await;
}

#[tokio::test]
async fn a_network_with_no_address_is_why_it_does_not_run_and_stays_in_the_menu() {
    let (library, _temp) = test_manager().await;
    let networks = FakeNetworks::default();
    networks.set(&[("en5", [10, 0, 0, 5])]);
    let controller = controller_on(&library, Some("s3cret"), &networks);
    let (_taken, port) = taken_port();
    controller
        .apply_config(config(port, "listener", ChosenNetwork::Interface("en0".to_string())))
        .await;

    let view = controller.view().await;
    assert_eq!(
        view.status,
        not_running(&[NotRunning::NetworkGone { interface: "en0".to_string() }])
    );
    assert_eq!(
        view.networks,
        vec![
            NetworkChoice { interface: "en0".to_string(), address: None },
            NetworkChoice {
                interface: "en5".to_string(),
                address: Some(Ipv4Addr::new(10, 0, 0, 5))
            },
        ]
    );
    assert_never_tried(&controller).await;
}

/// The network is kept as its interface: the server stops when the interface
/// has no address and starts when it has one again, with no change to the
/// settings. (The interface here is reached at a loopback address, which is
/// all a test may bind.)
#[tokio::test]
async fn the_server_follows_its_network_as_the_interface_loses_and_gains_an_address() {
    let (library, _temp) = test_manager().await;
    let networks = FakeNetworks::default();
    networks.set(&[("en0", [127, 0, 0, 1])]);
    let controller = controller_on(&library, Some("s3cret"), &networks);
    let reserved = ReservedPort::reserve();
    let port = reserved.number();
    controller
        .apply_config(config(port, "listener", ChosenNetwork::Interface("en0".to_string())))
        .await;
    assert_eq!(
        status(&controller).await,
        SubsonicStatus::Running {
            addresses: vec![ServedAddress {
                url: format!("http://127.0.0.1:{port}"),
                interface: Some("en0".to_string()),
            }],
        }
    );

    networks.set(&[]);
    controller.networks_changed().await;
    assert_eq!(
        status(&controller).await,
        not_running(&[NotRunning::NetworkGone { interface: "en0".to_string() }])
    );
    assert!(port_is_free(port), "the server must have let go of the port");

    networks.set(&[("en0", [127, 0, 0, 1])]);
    controller.networks_changed().await;
    assert!(matches!(status(&controller).await, SubsonicStatus::Running { .. }));
    assert!(signs_in(port, "listener", "s3cret").await);
    controller.shutdown().await;
}

/// On every network the server listens everywhere and tells each address an
/// app can reach it at, by its network, as networks come and go.
#[tokio::test]
async fn on_every_network_each_address_is_listed_as_networks_come_and_go() {
    let (library, _temp) = test_manager().await;
    let networks = FakeNetworks::default();
    networks.set(&[("en0", [192, 168, 1, 20]), ("utun4", [100, 64, 0, 3])]);
    let controller = controller_on(&library, Some("s3cret"), &networks);
    let reserved = ReservedPort::reserve();
    let port = reserved.number();
    controller.apply_config(config(port, "listener", ChosenNetwork::Every)).await;
    let address = |host: &str, interface: &str| ServedAddress {
        url: format!("http://{host}:{port}"),
        interface: Some(interface.to_string()),
    };
    assert_eq!(
        status(&controller).await,
        SubsonicStatus::Running {
            addresses: vec![address("192.168.1.20", "en0"), address("100.64.0.3", "utun4")],
        }
    );

    networks.set(&[("en0", [192, 168, 1, 21])]);
    controller.networks_changed().await;
    assert_eq!(
        status(&controller).await,
        SubsonicStatus::Running { addresses: vec![address("192.168.1.21", "en0")] }
    );
    assert!(signs_in(port, "listener", "s3cret").await, "the server was not restarted away");

    networks.set(&[]);
    controller.networks_changed().await;
    assert_eq!(
        status(&controller).await,
        SubsonicStatus::Running {
            addresses: vec![ServedAddress {
                url: format!("http://localhost:{port}"),
                interface: None
            }],
        },
        "on no network it is still reached at this machine"
    );
    controller.shutdown().await;
}

#[tokio::test]
async fn a_changed_port_moves_the_server_and_frees_the_old_one() {
    let (library, _temp) = test_manager().await;
    let controller = controller(&library, Some("s3cret"));
    let reserved = (ReservedPort::reserve(), ReservedPort::reserve());
    let (first, second) = (reserved.0.number(), reserved.1.number());
    controller.apply_config(enabled_config(first, "listener")).await;
    controller.apply_config(enabled_config(second, "listener")).await;
    assert!(matches!(status(&controller).await, SubsonicStatus::Running { .. }));
    assert!(signs_in(second, "listener", "s3cret").await);
    assert!(port_is_free(first));
    controller.shutdown().await;
}

/// A username or password change applies to the next sign-in, on the server
/// as it runs.
#[tokio::test]
async fn a_changed_username_or_password_applies_to_the_next_sign_in_without_a_restart() {
    let (library, _temp) = test_manager().await;
    let password = Arc::new(Mutex::new(Some("first".to_string())));
    let provider_password = password.clone();
    let controller = SubsonicServerController::new(
        served(&library),
        Arc::new(move || {
            let password = provider_password.lock().unwrap().clone();
            Box::pin(async move { Ok(password) })
        }),
        FakeNetworks::default().lister(),
        Diagnostics::noop(),
    );
    let reserved = ReservedPort::reserve();
    let port = reserved.number();
    controller.apply_config(enabled_config(port, "listener")).await;
    let mut watch = controller.watch();
    watch.next().await.unwrap();
    assert!(signs_in(port, "listener", "first").await);

    *password.lock().unwrap() = Some("second".to_string());
    controller.read_password_again().await;
    assert!(!signs_in(port, "listener", "first").await);
    assert!(signs_in(port, "listener", "second").await);

    controller.apply_config(enabled_config(port, "renamed")).await;
    assert!(!signs_in(port, "listener", "second").await);
    assert!(signs_in(port, "renamed", "second").await);
    controller.shutdown().await;
}

/// The password arriving is what starts a server that was waiting for it, and
/// a view says a password is saved.
#[tokio::test]
async fn a_saved_password_starts_a_server_that_was_waiting_for_it() {
    let (library, _temp) = test_manager().await;
    let password = Arc::new(Mutex::new(None));
    let provider_password = password.clone();
    let controller = SubsonicServerController::new(
        served(&library),
        Arc::new(move || {
            let password = provider_password.lock().unwrap().clone();
            Box::pin(async move { Ok(password) })
        }),
        FakeNetworks::default().lister(),
        Diagnostics::noop(),
    );
    let reserved = ReservedPort::reserve();
    controller.apply_config(enabled_config(reserved.number(), "listener")).await;
    assert!(!controller.view().await.password_saved);

    *password.lock().unwrap() = Some("s3cret".to_string());
    controller.read_password_again().await;
    let view = controller.view().await;
    assert!(view.password_saved);
    assert!(matches!(view.status, SubsonicStatus::Running { .. }));
    controller.shutdown().await;
}

#[tokio::test]
async fn switching_off_stops_the_server_and_frees_the_port() {
    let (library, _temp) = test_manager().await;
    let controller = controller(&library, Some("s3cret"));
    let reserved = ReservedPort::reserve();
    let port = reserved.number();
    controller.apply_config(enabled_config(port, "listener")).await;
    controller.apply_config(SubsonicConfig::disabled_default()).await;
    assert_eq!(status(&controller).await, SubsonicStatus::Off);
    assert!(port_is_free(port));
}

#[tokio::test]
async fn shutdown_frees_the_port() {
    let (library, _temp) = test_manager().await;
    let controller = controller(&library, Some("s3cret"));
    let reserved = ReservedPort::reserve();
    let port = reserved.number();
    controller.apply_config(enabled_config(port, "listener")).await;
    controller.shutdown().await;
    assert!(port_is_free(port), "shutdown must release the bound port");
}
