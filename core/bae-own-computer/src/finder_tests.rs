//! Finding the keeping computer over mDNS, on loopback alone.

use super::*;
use crate::keeping::tests::{Kept, TestNetwork};
use coven::ComputerFinder;
use futures_util::StreamExt;

/// The addresses a device is given for the computer that keeps `kept`.
fn look(network: &LocalNetwork, kept: &Kept) -> coven::FoundAddresses {
    network.look(kept.key)
}

async fn found(addresses: &mut coven::FoundAddresses) -> String {
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, addresses.next())
        .await
        .expect("the computer was never found")
        .expect("a look gives addresses until it is dropped")
        .to_string()
}

/// A device finds the computer that serves its library, and again each time it
/// starts anew because the app came to the front.
#[tokio::test(flavor = "multi_thread")]
async fn a_device_finds_the_computer_that_serves() {
    let loopback = TestNetwork::new();
    let kept = Kept::serving(&loopback).await;
    let network = loopback.local_network();
    let mut addresses = look(&network, &kept);
    assert_eq!(found(&mut addresses).await, kept.address());
    network.came_to_front();
    assert_eq!(found(&mut addresses).await, kept.address());
    kept.close().await;
}
