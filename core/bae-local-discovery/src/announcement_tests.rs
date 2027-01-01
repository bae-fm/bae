use super::*;
use crate::advert::{ChangeSource, ServiceAdvert, ServiceChange};
use crate::test_network::{exclusive_port, found_at, TestNetwork, FIRST, SECOND, SERVED};
use crate::ServiceBrowser;
use bae_diagnostics::Diagnostics;

fn key() -> KeyHash {
    KeyHash::of(b"the public key of a computer")
}

fn one(interface: &str) -> ChosenNetwork {
    ChosenNetwork::Interface(interface.to_string())
}

/// A stranger's browse for computers.
struct Stranger {
    browser: ServiceBrowser,
    changes: ChangeSource,
}

impl Stranger {
    /// Listen on `network`, for what is announced from now on.
    fn listens(network: &TestNetwork) -> Self {
        let (browser, sources) =
            ServiceBrowser::start("test", &[COMPUTER], &network.transport(), &Diagnostics::noop())
                .unwrap();
        let (_, changes) = sources.into_iter().next().unwrap();
        // One computer's few events fit in the channel that nobody reads yet.
        browser.has_begun().unwrap();
        Self { browser, changes }
    }

    /// What the stranger hears first.
    async fn hears(self) -> ServiceAdvert {
        let change = tokio::time::timeout(
            bae_util::test_channels::HANG_GUARD,
            Diagnostics::noop().blocking("overhear an announcement", self.changes),
        )
        .await
        .expect("the announcement is heard")
        .unwrap();
        self.browser.stop();
        match change {
            Some(ServiceChange::Resolved(advert)) => advert,
            other => panic!("expected an announced computer, got {other:?}"),
        }
    }
}

#[tokio::test]
async fn a_search_finds_a_computer_follows_its_addresses_and_loses_it() {
    let network = TestNetwork::new(&[("en0", FIRST)]);
    let mut search = network.search(&key());
    let stranger = Stranger::listens(&network);
    let mut announcement = network.announce(&key(), ChosenNetwork::Every).await.unwrap();
    found_at(&mut search, &[FIRST]).await;

    network.list(Ok(vec![("en0", FIRST), ("en1", SECOND)]));
    announcement.networks_changed().await.unwrap();
    found_at(&mut search, &[FIRST, SECOND]).await;
    let advert = stranger.hears().await;
    assert_eq!(advert.fullname, format!("{}._bae._tcp.local.", key().label()));

    network.list(Ok(vec![("en0", FIRST)]));
    announcement.networks_changed().await.unwrap();
    found_at(&mut search, &[FIRST]).await;

    announcement.stop().await;
    found_at(&mut search, &[]).await;
}

/// The names and the record hold the key's hash and nothing of the machine.
#[tokio::test]
async fn an_announcement_says_the_hash_of_the_key_and_no_name() {
    let network = TestNetwork::new(&[("en0", FIRST)]);
    let stranger = Stranger::listens(&network);
    let announcement = network.announce(&key(), ChosenNetwork::Every).await.unwrap();

    let advert = stranger.hears().await;

    // The SHA-256 of the key's bytes, as another program computes it.
    let hash = "7b85bcb42554c04032aa762896844a73476d957ac00ef463658a5bb09d2de2b5".to_string();
    let service = announcement.service(&[FIRST]).unwrap();
    assert_eq!(service.get_hostname(), format!("{}.local.", &hash[..32]));
    assert_eq!(advert.fullname, format!("{}._bae._tcp.local.", &hash[..32]));
    assert_eq!(advert.txt, [("key".to_string(), hash)].into());
    assert_eq!((advert.port, advert.addresses), (SERVED, vec![IpAddr::V4(FIRST)]));
    announcement.stop().await;
}

#[tokio::test]
async fn one_network_is_announced_alone() {
    let network = TestNetwork::new(&[("en0", FIRST), ("en1", SECOND)]);
    let stranger = Stranger::listens(&network);
    let _announcement = network.announce(&key(), one("en0")).await.unwrap();

    assert_eq!(stranger.hears().await.addresses, [IpAddr::V4(FIRST)]);
}

#[tokio::test]
async fn this_machine_alone_is_not_announced() {
    let network = TestNetwork::new(&[("en0", FIRST)]);
    let announcement = network.announce(&key(), ChosenNetwork::ThisMachine).await.unwrap();

    assert!(announcement.announced.is_none());
}

/// A VPN has an address and no multicast, so it is as if it had none.
#[tokio::test]
async fn a_point_to_point_link_is_not_announced_on() {
    let network = TestNetwork::new(&[("utun4", FIRST)]);
    for chosen in [one("utun4"), ChosenNetwork::Every] {
        let announcement = network.announce(&key(), chosen).await.unwrap();
        assert!(announcement.announced.is_none());
    }
}

#[tokio::test]
async fn a_network_that_connects_later_is_announced_then() {
    let network = TestNetwork::new(&[]);
    let mut announcement = network.announce(&key(), one("en0")).await.unwrap();
    assert!(announcement.announced.is_none());
    let mut search = network.search(&key());

    network.list(Ok(vec![("en0", FIRST)]));
    announcement.networks_changed().await.unwrap();

    found_at(&mut search, &[FIRST]).await;
}

#[tokio::test]
async fn a_port_another_program_keeps_to_itself_is_a_failure() {
    let mut network = TestNetwork::new(&[("en0", FIRST)]);
    let (_held, port) = exclusive_port();
    network.port = port;

    let failed = network.announce(&key(), ChosenNetwork::Every).await.err();

    assert!(
        matches!(failed, Some(AnnounceError::Transport(TransportError::Port { port: p, .. })) if p == port.0),
        "{failed:?}"
    );
}

/// 192.0.2.1 is an address for documentation, which no machine has.
#[tokio::test]
async fn an_address_the_machine_does_not_have_is_a_failure() {
    let network = TestNetwork::new(&[("en0", Ipv4Addr::new(192, 0, 2, 1))]);

    let failed = network.announce(&key(), ChosenNetwork::Every).await.err();

    assert!(
        matches!(failed, Some(AnnounceError::Transport(TransportError::Group(_)))),
        "{failed:?}"
    );
}

#[test]
fn a_refused_send_is_a_failure() {
    let network = TestNetwork::new(&[]);

    let failed = check_sends(network.port, &[Ipv4Addr::new(192, 0, 2, 1)]);
    assert!(matches!(failed, Err(TransportError::Send(_))), "{failed:?}");

    check_sends(network.port, &[Ipv4Addr::new(192, 0, 2, 1), FIRST]).expect("one address sends");
}

/// The order of the networks doesn't decide which failure is told.
#[test]
fn a_send_that_macos_refuses_is_told_apart_from_other_failures() {
    use std::io::ErrorKind::{AddrNotAvailable, HostUnreachable, NetworkDown};
    let unsent = |kinds: &[std::io::ErrorKind]| {
        TransportError::unsent(kinds.iter().map(|kind| (*kind).into()).collect())
    };

    for kinds in [
        &[HostUnreachable][..],
        &[HostUnreachable, AddrNotAvailable],
        &[NetworkDown, HostUnreachable],
    ] {
        let unreachable = unsent(kinds);
        let not_allowed = matches!(unreachable, Some(TransportError::NotAllowed(_)));
        assert_eq!(not_allowed, cfg!(target_os = "macos"), "{kinds:?}: {unreachable:?}");
    }

    let down = unsent(&[NetworkDown]);
    assert!(matches!(down, Some(TransportError::Send(_))), "{down:?}");
    assert!(unsent(&[]).is_none());
}

#[tokio::test]
async fn unread_addresses_withdraw_the_announcement_until_they_are_read() {
    let network = TestNetwork::new(&[("en0", FIRST)]);
    let mut search = network.search(&key());
    let mut announcement = network.announce(&key(), ChosenNetwork::Every).await.unwrap();
    found_at(&mut search, &[FIRST]).await;

    network.list(Err("the system refused"));
    let failed = announcement.networks_changed().await;
    assert!(matches!(failed, Err(AnnounceError::Networks(_))), "{failed:?}");
    found_at(&mut search, &[]).await;

    network.list(Ok(vec![("en0", FIRST)]));
    announcement.networks_changed().await.unwrap();
    found_at(&mut search, &[FIRST]).await;
}

#[tokio::test]
async fn an_announcement_that_ends_by_itself_says_so_and_starts_again() {
    let network = TestNetwork::new(&[("en0", FIRST)]);
    let mut announcement = network.announce(&key(), ChosenNetwork::Every).await.unwrap();

    announcement.end_by_itself();
    let ended = announcement.ended().await;
    assert!(matches!(ended, AnnounceError::Ended), "{ended:?}");

    let mut search = network.search(&key());
    announcement.networks_changed().await.unwrap();
    found_at(&mut search, &[FIRST]).await;
}

/// The addresses are the same, and nobody waited for the end.
#[tokio::test]
async fn an_end_nobody_has_heard_of_is_not_taken_for_an_announcement() {
    let network = TestNetwork::new(&[("en0", FIRST)]);
    let mut announcement = network.announce(&key(), ChosenNetwork::Every).await.unwrap();
    let ended = announcement.announced.as_ref().unwrap().news.clone();
    announcement.end_by_itself();
    while ended.recv_async().await.is_ok() {}

    let mut search = network.search(&key());
    announcement.networks_changed().await.unwrap();

    found_at(&mut search, &[FIRST]).await;
}
