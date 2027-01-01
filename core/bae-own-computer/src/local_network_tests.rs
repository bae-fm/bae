//! What the local network says to the rest of bae.

use super::*;
use futures_util::FutureExt;

/// What `refusal` gives at once, or none while it waits.
fn given(refusal: &mut RefusalWatch) -> Option<Option<bool>> {
    refusal.next().now_or_never()
}

#[test]
fn a_refusal_is_told_each_time_it_changes() {
    let network = LocalNetwork::empty(Diagnostics::noop());
    let mut refusal = network.refusal();
    assert_eq!(given(&mut refusal), Some(Some(false)));
    network.tell_refused(false);
    assert_eq!(given(&mut refusal), None);
    network.tell_refused(true);
    assert_eq!(given(&mut refusal), Some(Some(true)));
    network.tell_refused(true);
    assert_eq!(given(&mut refusal), None);

    drop(network);
    assert_eq!(given(&mut refusal), Some(None));
}
