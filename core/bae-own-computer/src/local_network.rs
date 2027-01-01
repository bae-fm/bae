//! The local network as this process uses it to find the computer that keeps a
//! library, and to announce one.

use std::collections::BTreeSet;
use std::net::SocketAddrV4;
use std::sync::Arc;

use bae_diagnostics::Diagnostics;
use bae_local_discovery::{KeyHash, KeySearch, SearchEnded, Transport};
use tokio::sync::watch;
use tracing::warn;

/// What makes the system hand bae the multicast packets that answers to a
/// search arrive in, where it has to be asked: Android drops them otherwise.
/// Each `acquire` is matched by one `release`.
pub trait MulticastLock: Send + Sync {
    fn acquire(&self);
    fn release(&self);
}

/// The local network for one process. Each library the process opens, and each
/// call that has none yet, looks for the computer through the same one. Clones
/// share it.
#[derive(Clone)]
pub struct LocalNetwork {
    shared: Arc<Shared>,
}

struct Shared {
    /// What is searched and announced over; none in a test that has no
    /// network, where nothing is found.
    transport: Option<Transport>,
    multicast: Option<Arc<dyn MulticastLock>>,
    diagnostics: Diagnostics,
    /// Whether the last search the process started was refused.
    refused: watch::Sender<bool>,
    /// Counts the times the app came to the front.
    front: watch::Sender<u64>,
}

impl LocalNetwork {
    /// The networks this device is on. `multicast` is the lock a search takes,
    /// where the system asks for one.
    pub fn new(diagnostics: Diagnostics, multicast: Option<Arc<dyn MulticastLock>>) -> Self {
        Self::over(Some(Transport::local_network()), diagnostics, multicast)
    }

    /// A network with nothing on it: a search finds nobody and nobody hears an
    /// announcement.
    #[cfg(any(test, feature = "empty-network"))]
    pub fn empty(diagnostics: Diagnostics) -> Self {
        Self::over(None, diagnostics, None)
    }

    pub(crate) fn over(
        transport: Option<Transport>,
        diagnostics: Diagnostics,
        multicast: Option<Arc<dyn MulticastLock>>,
    ) -> Self {
        Self {
            shared: Arc::new(Shared {
                transport,
                multicast,
                diagnostics,
                refused: watch::Sender::new(false),
                front: watch::Sender::new(0),
            }),
        }
    }

    /// The app came to the front. The person may have turned the local network
    /// on for bae, which the system tells nobody, so each search starts again,
    /// and so does an announcement that failed.
    pub fn came_to_front(&self) {
        self.shared.front.send_modify(|times| *times += 1);
    }

    /// Follow the times the app comes to the front from now on.
    pub fn front(&self) -> FrontSignal {
        FrontSignal(self.shared.front.subscribe())
    }

    /// Follow whether the system refuses bae the local network, as the last
    /// search heard it.
    pub fn refusal(&self) -> RefusalWatch {
        RefusalWatch { refused: self.shared.refused.subscribe(), told: None }
    }

    #[cfg(desktop)]
    pub(crate) fn transport(&self) -> Option<&Transport> {
        self.shared.transport.as_ref()
    }

    /// Start looking for the computer with the key `key` is the hash of, off
    /// the async threads, since a start opens sockets. None when there is no
    /// network to look on, or the start failed, which is logged.
    pub(crate) async fn search(&self, key: &KeyHash) -> Option<Search> {
        let transport = self.shared.transport.clone()?;
        let hold = self.shared.multicast.clone().map(MulticastHold::take);
        let (key, diagnostics) = (key.clone(), self.shared.diagnostics.clone());
        let started = self
            .shared
            .diagnostics
            .blocking("look for the computer that keeps the library", move || {
                KeySearch::start(key, &transport, &diagnostics)
            })
            .await;
        match started {
            Ok(Ok(search)) => {
                self.tell_refused(search.not_allowed());
                Some(Search { search, _hold: hold })
            }
            Ok(Err(error)) => {
                warn!("couldn't look for the computer that keeps the library: {error}");
                self.tell_refused(error.is_not_allowed());
                None
            }
            Err(failed) => {
                warn!("couldn't look for the computer that keeps the library: {failed}");
                None
            }
        }
    }

    pub(crate) fn tell_refused(&self, refused: bool) {
        self.shared.refused.send_if_modified(|told| std::mem::replace(told, refused) != refused);
    }
}

/// A search, and the multicast lock for as long as it runs.
pub(crate) struct Search {
    search: KeySearch,
    _hold: Option<MulticastHold>,
}

impl Search {
    /// Wait until the addresses the computer answers at change, and return
    /// them.
    pub(crate) async fn next(&mut self) -> Result<BTreeSet<SocketAddrV4>, SearchEnded> {
        self.search.next().await
    }

    /// Whether the system refuses the search the local network.
    pub(crate) fn not_allowed(&self) -> bool {
        self.search.not_allowed()
    }
}

struct MulticastHold(Arc<dyn MulticastLock>);

impl MulticastHold {
    fn take(lock: Arc<dyn MulticastLock>) -> Self {
        lock.acquire();
        Self(lock)
    }
}

impl Drop for MulticastHold {
    fn drop(&mut self) {
        self.0.release();
    }
}

/// The times the app comes to the front.
pub struct FrontSignal(watch::Receiver<u64>);

impl FrontSignal {
    /// Wait until the app comes to the front.
    pub async fn next(&mut self) {
        if self.0.changed().await.is_err() {
            // The process has dropped its local network, and tells no more.
            std::future::pending().await
        }
    }
}

/// One follower's watch on whether the system refuses bae the local network.
pub struct RefusalWatch {
    refused: watch::Receiver<bool>,
    /// What [`Self::next`] gave last.
    told: Option<bool>,
}

impl RefusalWatch {
    /// Whether it does now on the first call, then each time that changes; none
    /// once the process has dropped its local network.
    pub async fn next(&mut self) -> Option<bool> {
        loop {
            let refused = *self.refused.borrow_and_update();
            if self.told != Some(refused) {
                self.told = Some(refused);
                return Some(refused);
            }
            self.refused.changed().await.ok()?;
        }
    }
}

#[cfg(test)]
#[path = "local_network_tests.rs"]
mod tests;
