//! Finding the keeping computer over mDNS, on loopback alone.

use super::*;
use crate::keeping::tests::{Kept, TestNetwork};
use coven::ComputerFinder;
use futures_util::StreamExt;

/// The address that `addresses` gives next, from a search that starts while the
/// computer that keeps `kept` is off the network and has begun when it comes
/// back.
///
/// On a port other than mDNS's own, the answer to a search goes to one of the
/// sockets that share the port, which can be another one than the search's. So
/// the search has to hear the computer announce itself.
async fn found_as_it_comes_back(
    addresses: &mut coven::FoundAddresses,
    network: &LocalNetwork,
    kept: &mut Kept,
    loopback: &TestNetwork,
) -> String {
    kept.leaves(loopback).await;
    // A search says whether the system refuses it once it has begun.
    network.tell_refused(true);
    let mut refusal = network.refusal();
    let comes_back = async {
        while refusal.next().await.expect("the network is there") {}
        kept.comes_back(loopback).await;
    };
    let finds = async { tokio::join!(addresses.next(), comes_back) };
    let (found, ()) = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, finds)
        .await
        .expect("the computer was never found");
    found.expect("a look gives addresses until it is dropped").to_string()
}

/// A device finds the computer that serves its library. The app coming to the
/// front starts the search anew, which finds the computer too.
#[tokio::test(flavor = "multi_thread")]
async fn a_device_finds_the_computer_that_serves() {
    let loopback = TestNetwork::new();
    let mut kept = Kept::serving(&loopback).await;
    let network = loopback.local_network();
    let mut addresses = network.look(kept.key);
    let found = found_as_it_comes_back(&mut addresses, &network, &mut kept, &loopback).await;
    assert_eq!(found, kept.address());

    network.came_to_front();
    let found = found_as_it_comes_back(&mut addresses, &network, &mut kept, &loopback).await;
    assert_eq!(found, kept.address());
    kept.close().await;
}
