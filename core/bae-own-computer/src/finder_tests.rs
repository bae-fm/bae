//! Finding the keeping computer over mDNS, on loopback alone.

use super::*;
use crate::keeping::tests::{Kept, TestNetwork};
use coven::ComputerFinder;
use futures_util::StreamExt;
use std::sync::Arc;
use tokio::sync::watch;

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

/// Counts the searches, each of which holds the lock.
struct Searches(watch::Sender<usize>);

impl crate::MulticastLock for Searches {
    fn acquire(&self) {
        self.0.send_modify(|begun| *begun += 1);
    }

    fn release(&self) {}
}

/// A device finds the computer that serves its library. The app coming to the
/// front starts the search anew, which finds the computer too.
///
/// The computer announces itself again for the second search. On a port other
/// than mDNS's own, the answer to a search goes to one of the sockets that
/// share the port, which on Linux is another one than the search's.
#[tokio::test(flavor = "multi_thread")]
async fn a_device_finds_the_computer_that_serves() {
    let loopback = TestNetwork::new();
    let mut kept = Kept::serving(&loopback).await;
    let (counted, mut searches) = watch::channel(0);
    let network = loopback.local_network_with(Some(Arc::new(Searches(counted))));
    let mut addresses = look(&network, &kept);
    assert_eq!(found(&mut addresses).await, kept.address());

    network.came_to_front();
    let announces = async {
        searches.wait_for(|begun| *begun == 2).await.expect("the network counts its searches");
        kept.reconnects(&loopback).await;
    };
    let (address, ()) = tokio::join!(found(&mut addresses), announces);
    assert_eq!(address, kept.address());
    kept.close().await;
}
