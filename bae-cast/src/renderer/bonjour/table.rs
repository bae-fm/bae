//! What the system's Bonjour service has told bae about each service, and the
//! [`ServiceChange`]s that follow from it. It reads no socket: [`super::ffi`]
//! feeds it each answer and carries out the lookups it asks for.
//!
//! Bonjour answers a browse with the instance's name only. A resolve then gives
//! its host name, port and TXT record, and an address lookup of that host gives
//! the addresses, which come and go one at a time. A service is a
//! [`ServiceChange::Resolved`] once it has an address, and a
//! [`ServiceChange::Removed`] when its last address or its last sighting goes.
//! The same service can be seen on several network interfaces, so it stays until
//! every one of them has lost it.

use std::collections::{HashMap, HashSet};
use std::net::IpAddr;

use crate::renderer::advert::{ServiceAdvert, ServiceChange};
use crate::renderer::discovery::RendererServiceType;

/// The identity of a browsed service: its instance name, type and domain.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ServiceKey {
    pub service_type: RendererServiceType,
    pub name: String,
    pub domain: String,
}

impl ServiceKey {
    /// The service's full name as an mDNS browse reports it
    /// (`Living Room._googlecast._tcp.local.`), which the discoveries take the
    /// instance name from.
    fn fullname(&self) -> String {
        format!("{}.{}{}", self.name, self.service_type.bonjour_service_type(), self.domain)
    }
}

/// What a resolve of a service answered, until its host name changes.
struct Resolution {
    host: String,
    port: u16,
    txt: HashMap<String, String>,
}

#[derive(Default)]
struct Entry {
    /// The interfaces that currently see the service.
    interfaces: HashSet<u32>,
    resolution: Option<Resolution>,
    /// The addresses the host currently has. Whether the service has been
    /// reported as resolved is whether this is non-empty.
    addresses: Vec<IpAddr>,
}

impl Entry {
    fn advert(&self, key: &ServiceKey) -> Option<ServiceAdvert> {
        let resolution = self.resolution.as_ref()?;
        if self.addresses.is_empty() {
            return None;
        }
        Some(ServiceAdvert {
            fullname: key.fullname(),
            port: resolution.port,
            addresses: self.addresses.clone(),
            txt: resolution.txt.clone(),
        })
    }
}

/// The services Bonjour has reported.
#[derive(Default)]
pub(crate) struct BonjourTable {
    entries: HashMap<ServiceKey, Entry>,
}

/// What a sighting of a service asks of the caller.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Sighting {
    /// A service not seen before: resolve it.
    New,
    /// A service already being resolved, seen on another interface.
    Known,
}

/// What a resolve answer asks of the caller.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Resolved {
    /// The host name differs from before, so its addresses are asked for again.
    pub look_up_host: bool,
    pub change: Option<ServiceChange>,
}

/// What the loss of a service on one interface asks of the caller.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Lost {
    /// No interface sees the service any more: stop resolving it.
    pub gone: bool,
    pub change: Option<ServiceChange>,
}

impl BonjourTable {
    /// A browse found `key` on `interface`.
    pub(crate) fn found(&mut self, key: &ServiceKey, interface: u32) -> Sighting {
        let known = self.entries.contains_key(key);
        self.entries.entry(key.clone()).or_default().interfaces.insert(interface);
        if known {
            Sighting::Known
        } else {
            Sighting::New
        }
    }

    /// A resolve of `key` answered with `host`, `port` and its TXT record.
    pub(crate) fn resolved(
        &mut self,
        key: &ServiceKey,
        host: &str,
        port: u16,
        txt: HashMap<String, String>,
    ) -> Resolved {
        let Some(entry) = self.entries.get_mut(key) else {
            return Resolved { look_up_host: false, change: None };
        };
        let look_up_host = entry.resolution.as_ref().is_none_or(|known| known.host != host);
        if look_up_host {
            entry.addresses.clear();
        }
        entry.resolution = Some(Resolution { host: host.to_string(), port, txt });
        Resolved { look_up_host, change: entry.advert(key).map(ServiceChange::Resolved) }
    }

    /// The address lookup for `key`'s host gained or lost `address`.
    pub(crate) fn address(
        &mut self,
        key: &ServiceKey,
        address: IpAddr,
        added: bool,
    ) -> Option<ServiceChange> {
        let entry = self.entries.get_mut(key)?;
        let had = !entry.addresses.is_empty();
        if added {
            if !entry.addresses.contains(&address) {
                entry.addresses.push(address);
            }
        } else {
            entry.addresses.retain(|known| *known != address);
        }
        match (had, entry.advert(key)) {
            (_, Some(advert)) => Some(ServiceChange::Resolved(advert)),
            (true, None) => Some(ServiceChange::Removed { fullname: key.fullname() }),
            (false, None) => None,
        }
    }

    /// Every service reported as resolved goes away, as when the connection to
    /// Bonjour ends and nothing can confirm them: the changes that remove them,
    /// each with the service type it was reported under.
    pub(crate) fn remove_all(&mut self) -> Vec<(RendererServiceType, ServiceChange)> {
        std::mem::take(&mut self.entries)
            .into_iter()
            .filter(|(key, entry)| entry.advert(key).is_some())
            .map(|(key, _)| (key.service_type, ServiceChange::Removed { fullname: key.fullname() }))
            .collect()
    }

    /// A browse lost `key` on `interface`.
    pub(crate) fn lost(&mut self, key: &ServiceKey, interface: u32) -> Lost {
        let Some(entry) = self.entries.get_mut(key) else {
            return Lost { gone: false, change: None };
        };
        entry.interfaces.remove(&interface);
        if !entry.interfaces.is_empty() {
            return Lost { gone: false, change: None };
        }
        let reported = entry.advert(key).is_some();
        self.entries.remove(key);
        Lost {
            gone: true,
            change: reported.then(|| ServiceChange::Removed { fullname: key.fullname() }),
        }
    }
}

/// The key/value pairs of a TXT record as `DNSServiceResolve` returns it: a run
/// of strings, each one length byte then that many bytes of `key=value`, or of
/// `key` alone for a key with no value. Keys are lower-cased, as the discoveries
/// look them up. A string with no key is skipped, and a length that runs past
/// the record ends it.
pub(crate) fn parse_txt(record: &[u8]) -> HashMap<String, String> {
    let mut pairs = HashMap::new();
    let mut rest = record;
    while let Some((&len, tail)) = rest.split_first() {
        let len = usize::from(len);
        if len > tail.len() {
            break;
        }
        let (entry, tail) = tail.split_at(len);
        rest = tail;
        let entry = String::from_utf8_lossy(entry);
        let (key, value) = entry.split_once('=').unwrap_or((&entry, ""));
        if !key.is_empty() {
            pairs.entry(key.to_ascii_lowercase()).or_insert_with(|| value.to_string());
        }
    }
    pairs
}

#[cfg(test)]
#[path = "table_tests.rs"]
mod tests;
