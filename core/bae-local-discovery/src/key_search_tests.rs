use std::collections::BTreeSet;
use std::net::{Ipv4Addr, SocketAddrV4};

use bae_diagnostics::Diagnostics;
use bae_networks::ChosenNetwork;
use bae_util::test_channels::HANG_GUARD;

use crate::test_network::{exclusive_port, found_at, found_at_port, TestNetwork, FIRST, SERVED};
use crate::{Interfaces, KeyHash, KeySearch, SearchEnded, Transport, TransportError};

/// Each computer serves another port, so finding the wrong one is another
/// answer.
#[tokio::test]
async fn a_search_finds_the_computer_with_its_key_among_others() {
    const OTHER: u16 = SERVED + 1;
    let network = TestNetwork::new(&[("en0", FIRST)]);
    let (wanted, other) = (KeyHash::of(b"wanted"), KeyHash::of(b"other"));
    let (mut search, mut other_search) = (network.search(&wanted), network.search(&other));
    let _other_announced =
        network.announce_port(&other, OTHER, ChosenNetwork::Every).await.unwrap();
    found_at_port(&mut other_search, &[FIRST], OTHER).await;

    let _wanted_announced = network.announce(&wanted, ChosenNetwork::Every).await.unwrap();

    let first = tokio::time::timeout(HANG_GUARD, search.next()).await.expect("an answer comes");
    assert_eq!(first, Ok([SocketAddrV4::new(FIRST, SERVED)].into()));
}

/// The computer said goodbye to a search that had not found it, and announces
/// itself again at once.
#[tokio::test]
async fn a_search_finds_a_computer_that_comes_back_right_after_its_goodbye() {
    let network = TestNetwork::new(&[("en0", FIRST)]);
    let key = KeyHash::of(b"wanted");
    let mut search = network.search(&key);

    network.send_response(&key, 0);
    network.send_response(&key, 120);

    found_at(&mut search, &[FIRST]).await;
}

#[tokio::test]
async fn a_search_that_ends_by_itself_reports_its_addresses_as_gone_first() {
    let network = TestNetwork::new(&[("en0", FIRST)]);
    let key = KeyHash::of(b"wanted");
    let mut search = network.search(&key);
    let _announced = network.announce(&key, ChosenNetwork::Every).await.unwrap();
    found_at(&mut search, &[FIRST]).await;

    search.end_by_itself();

    assert_eq!(search.next().await, Ok(BTreeSet::new()));
    assert_eq!(search.next().await, Err(SearchEnded));
}

fn failure(transport: Transport) -> TransportError {
    match KeySearch::start(KeyHash::of(b"wanted"), &transport, &Diagnostics::noop()) {
        Ok(_) => panic!("the search started over {transport:?}"),
        Err(error) => error,
    }
}

#[test]
fn a_search_says_why_it_could_not_start() {
    let network = TestNetwork::new(&[]);
    // 192.0.2.1 is an address for documentation, which no machine has.
    let nowhere = Interfaces::At(vec![Ipv4Addr::new(192, 0, 2, 1)]);
    let refused = failure(Transport { port: network.port, interfaces: nowhere });
    assert!(matches!(refused, TransportError::Group(_)), "{refused:?}");

    let (_held, port) = exclusive_port();
    let taken = failure(Transport { port, ..network.transport() });
    assert!(matches!(taken, TransportError::Port { port: p, .. } if p == port.0), "{taken:?}");
}
