//! What the local network says to the rest of bae.

use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;
use crate::keeping::tests::TestNetwork;
use futures_util::FutureExt;

/// A phone's multicast lock, which counts the holds on it.
#[derive(Default)]
struct CountedLock(AtomicUsize);

impl MulticastLock for CountedLock {
    fn acquire(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }

    fn release(&self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// A join or a restore searches before a library is open: nothing but the
/// network and the key is there.
#[tokio::test]
async fn a_search_holds_the_multicast_lock_until_it_ends() {
    let (net, lock) = (TestNetwork::new(), Arc::new(CountedLock::default()));
    let network =
        LocalNetwork::over(Some(net.transport()), Diagnostics::noop(), Some(lock.clone()));
    let held = || lock.0.load(Ordering::SeqCst);

    let key = KeyHash::of(b"the key of a computer");
    let first = network.search(&key).await.unwrap();
    let second = network.search(&key).await.unwrap();
    assert_eq!(held(), 2);
    drop(first);
    assert_eq!(held(), 1);
    drop(second);
    assert_eq!(held(), 0);
}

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
