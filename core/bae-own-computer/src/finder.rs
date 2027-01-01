//! The addresses that coven asks for: where the computer with one key
//! announces itself on the local network.

use std::collections::{BTreeSet, VecDeque};
use std::net::SocketAddrV4;

use bae_local_discovery::KeyHash;
use tracing::{debug, warn};

use crate::local_network::{FrontSignal, LocalNetwork, Search};

impl coven::ComputerFinder for LocalNetwork {
    fn look(&self, computer: coven::ComputerKey) -> coven::FoundAddresses {
        let looking = Looking {
            network: self.clone(),
            key: KeyHash::of(computer.as_bytes()),
            front: self.front(),
            stage: Stage::ToStart,
            found: VecDeque::new(),
        };
        Box::pin(futures_util::stream::unfold(looking, |mut looking| async move {
            let address = looking.next().await;
            Some((coven::ComputerAddress::from(std::net::SocketAddr::V4(address)), looking))
        }))
    }
}

/// One look for the computer, which its drop ends.
struct Looking {
    network: LocalNetwork,
    key: KeyHash,
    front: FrontSignal,
    stage: Stage,
    /// Addresses found and not yet given.
    found: VecDeque<SocketAddrV4>,
}

enum Stage {
    ToStart,
    Running {
        search: Search,
        /// The addresses the computer answers at, as the search last said.
        known: BTreeSet<SocketAddrV4>,
    },
    /// The search didn't start, or ended by itself. It starts again when the
    /// app comes to the front, and coven looks anew on another network.
    Ended,
}

impl Looking {
    /// The next address the computer announces. An address that it withdrew
    /// and announced again comes again, and so does each one after the search
    /// started anew.
    async fn next(&mut self) -> SocketAddrV4 {
        loop {
            if let Some(address) = self.found.pop_front() {
                return address;
            }
            match &mut self.stage {
                Stage::ToStart => {
                    self.stage = match self.network.search(&self.key).await {
                        Some(search) => Stage::Running { search, known: BTreeSet::new() },
                        None => Stage::Ended,
                    };
                }
                Stage::Ended => {
                    self.front.next().await;
                    self.stage = Stage::ToStart;
                }
                Stage::Running { search, known } => {
                    tokio::select! {
                        biased;
                        () = self.front.next() => self.stage = Stage::ToStart,
                        found = search.search.next() => match found {
                            Ok(now) => {
                                debug!("the computer that keeps the library answers at {now:?}");
                                self.found.extend(now.difference(known));
                                *known = now;
                            }
                            Err(ended) => {
                                warn!("{ended}");
                                self.network.tell_refused(search.search.not_allowed());
                                self.stage = Stage::Ended;
                            }
                        },
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "finder_tests.rs"]
mod tests;
