//! The app's pulls of whether the system refuses bae the local network.

use super::*;
use bae_diagnostics::Diagnostics;
use bae_own_computer::LocalNetwork;

/// The first pull answers at once. One that waits ends when the app cancels
/// the read, as each later one does.
#[tokio::test]
async fn a_refusal_pull_answers_then_waits_until_it_is_cancelled() {
    let network = LocalNetwork::empty(Diagnostics::noop());
    let pulls = RefusalPulls::new(network.refusal());
    assert!(!pulls.next().await.unwrap());

    let cancels = async {
        // The pull beside this one is polled first, and waits by now.
        pulls.cancel().await.unwrap();
    };
    let (waiting, ()) = tokio::join!(biased; pulls.next(), cancels);
    assert!(matches!(waiting, Err(BridgeError::Cancelled)), "{waiting:?}");
    assert!(matches!(pulls.next().await, Err(BridgeError::Cancelled)));
}

/// The process dropping its local network ends the pulls.
#[tokio::test]
async fn a_refusal_pull_ends_with_the_local_network() {
    let network = LocalNetwork::empty(Diagnostics::noop());
    let pulls = RefusalPulls::new(network.refusal());
    assert!(!pulls.next().await.unwrap());
    drop(network);
    assert!(matches!(pulls.next().await, Err(BridgeError::Cancelled)));
}
