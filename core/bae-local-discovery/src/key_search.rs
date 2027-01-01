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
    /// Whether the system refused to send as the search started.
    #[cfg(not(system_bonjour))]
    not_allowed: bool,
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
        let reader = match reader {
            Ok(reader) => reader,
            Err(error) => {
                browser.stop();
                return Err(TransportError::Thread(error));
            }
        };
        let search = Self {
            found,
            told: BTreeSet::new(),
            // After the browse has started, which is what makes macOS ask the
            // person the first time.
            #[cfg(desktop)]
            not_allowed: crate::mdns::not_allowed(transport),
            #[cfg(not(any(desktop, system_bonjour)))]
            not_allowed: false,
            running: Some((browser, reader)),
        };
        #[cfg(not(system_bonjour))]
        search.has_begun()?;
        Ok(search)
    }

    /// Wait until the search hears each announcement from then on. Its reader
    /// runs, so the browse has somebody to tell.
    #[cfg(not(system_bonjour))]
    fn has_begun(&self) -> Result<(), TransportError> {
        let (browser, _) = self.running.as_ref().expect("a search that hasn't dropped runs");
        browser.has_begun()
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

    /// Whether the system doesn't let bae use the local network, as far as it
    /// has told. macOS refused to send as the search started: the person
    /// refused, or hasn't answered yet, and the search goes on and finds
    /// nothing. iOS refuses through Bonjour, which ends the search. bae's own
    /// multicast on iOS can't tell, and Android, Windows and Linux ask nobody.
    pub fn not_allowed(&self) -> bool {
        #[cfg(not(system_bonjour))]
        {
            self.not_allowed
        }
        #[cfg(system_bonjour)]
        {
            self.running.as_ref().is_some_and(|(browser, _)| browser.not_allowed())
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
