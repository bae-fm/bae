//! What the local network says to the rest of bae.

use super::*;

#[tokio::test]
async fn a_refusal_is_told_each_time_it_changes() {
    let network = LocalNetwork::empty(Diagnostics::noop());
    let mut refusal = network.refusal();
    assert!(!*refusal.borrow_and_update());
    network.tell_refused(false);
    assert!(!refusal.has_changed().unwrap());
    network.tell_refused(true);
    assert!(refusal.has_changed().unwrap());
    assert!(*refusal.borrow_and_update());
    network.tell_refused(true);
    assert!(!refusal.has_changed().unwrap());
    assert!(network.is_refused());
}
