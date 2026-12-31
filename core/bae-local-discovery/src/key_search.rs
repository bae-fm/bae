//! Finding the computer with one public key on the local network.

use std::collections::{BTreeSet, HashMap};
use std::net::{IpAddr, SocketAddrV4};

use bae_diagnostics::{Diagnostics, ReportedThread};
use tokio::sync::watch;

use crate::advert::{ChangeSource, ServiceChange};
use crate::key_hash::{KeyHash, COMPUTER};
use crate::transport::{Transport, TransportError};
use crate::ServiceBrowser;

/// The search ended by itself. What it had found was reported as gone first.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("looking for the computer on the local network ended")]
pub struct SearchEnded;

/// A live search for the computer whose public key has one hash. Dropping it
/// ends the search, and waits for the thread that reads it.
///
/// A stranger can announce the same hash. What answers at an address proves
/// that it has the key when it is connected to.
pub struct KeySearch {
    found: watch::Receiver<BTreeSet<SocketAddrV4>>,
    told: BTreeSet<SocketAddrV4>,
    /// The browse and its reader, taken as the search drops.
    running: Option<(ServiceBrowser, ReportedThread)>,
}

impl KeySearch {
    /// Look for the computer with the key `key` is the hash of.
    pub fn start(
        key: KeyHash,
        transport: &Transport,
        diagnostics: &Diagnostics,
    ) -> Result<Self, TransportError> {
        let (browser, sources) =
            ServiceBrowser::start("computer search", &[COMPUTER], transport, diagnostics)?;
        let (_, changes) =
            sources.into_iter().next().expect("a started browse has a source for its one type");
        let (sender, found) = watch::channel(BTreeSet::new());
        // A reader that panicked can't keep the addresses current, so they are
        // gone. The search ends once both senders have dropped.
        let panicked = sender.clone();
        let reader = diagnostics.spawn_thread_reported(
            "computer search reader",
            move || read(&key, changes, &sender),
            move |_| {
                panicked.send_replace(BTreeSet::new());
            },
        );
        match reader {
            Ok(reader) => {
                Ok(Self { found, told: BTreeSet::new(), running: Some((browser, reader)) })
            }
            Err(error) => {
                browser.stop();
                Err(TransportError::Thread(error))
            }
        }
    }

    /// Wait until the addresses the computer answers at differ from the ones
    /// this returned last, which were none before the first call, and return
    /// them with their ports. None means that the computer is gone.
    pub async fn next(&mut self) -> Result<BTreeSet<SocketAddrV4>, SearchEnded> {
        loop {
            let found = self.found.borrow_and_update().clone();
            if found != self.told {
                self.told = found.clone();
                return Ok(found);
            }
            self.found.changed().await.map_err(|_closed| SearchEnded)?;
        }
    }

    #[cfg(all(test, desktop))]
    pub(crate) fn end_by_itself(&self) {
        let (browser, _) = self.running.as_ref().expect("a search that hasn't dropped runs");
        browser.end_by_itself();
    }
}

impl Drop for KeySearch {
    fn drop(&mut self) {
        if let Some((browser, reader)) = self.running.take() {
            // Stopping the browse ends its changes, so the reader ends.
            browser.stop();
            reader.join();
        }
    }
}

/// Tell `found` each address of the services that announce `key`, until the
/// browse ends.
fn read(key: &KeyHash, mut changes: ChangeSource, found: &watch::Sender<BTreeSet<SocketAddrV4>>) {
    let mut services: HashMap<String, Vec<SocketAddrV4>> = HashMap::new();
    while let Some(change) = changes() {
        match change {
            ServiceChange::Resolved(advert) if key.announced_by(&advert) => {
                let addresses = advert
                    .addresses
                    .iter()
                    .filter_map(|address| match address {
                        IpAddr::V4(address) => Some(SocketAddrV4::new(*address, advert.port)),
                        IpAddr::V6(_) => None,
                    })
                    .collect();
                services.insert(advert.fullname, addresses);
            }
            // Another computer, or one that announces another key now.
            ServiceChange::Resolved(advert) => {
                services.remove(&advert.fullname);
            }
            ServiceChange::Removed { fullname } => {
                services.remove(&fullname);
            }
        }
        found.send_replace(services.values().flatten().copied().collect());
    }
}
