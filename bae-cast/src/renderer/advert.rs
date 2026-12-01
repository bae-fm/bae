//! A service advertisement as Cast and AirPlay discovery read it, whichever
//! transport found it.
//!
//! bae finds Cast and AirPlay receivers through one of two transports, chosen
//! when it is built: its own mDNS browse, or the system's Bonjour service
//! (`system_bonjour`, set by `build.rs`). Each turns what it hears into
//! [`ServiceChange`]s, and the Cast and AirPlay discoveries read only those, so
//! the receivers they publish do not depend on the transport.

use std::collections::HashMap;
use std::net::IpAddr;

/// One resolved service: where it answers and what its TXT record says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ServiceAdvert {
    /// The service's full name (`Living Room._googlecast._tcp.local.`), which
    /// also names it when it goes away.
    pub fullname: String,
    pub port: u16,
    pub addresses: Vec<IpAddr>,
    /// The TXT record, with its keys in lower case.
    pub txt: HashMap<String, String>,
}

/// What a transport tells discovery about one service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ServiceChange {
    /// The service resolved, or resolved again with a new address or record.
    Resolved(ServiceAdvert),
    /// The service went away.
    Removed { fullname: String },
}

/// The changes one browsed service type reports, one per call: the next one,
/// waiting for it, or `None` once the browse has stopped.
pub(crate) type ChangeSource = Box<dyn FnMut() -> Option<ServiceChange> + Send>;

#[cfg(not(system_bonjour))]
impl ServiceChange {
    /// The change an mDNS event makes, or `None` for the events that make
    /// none: search lifecycle and the sighting of a service before it resolves
    /// carry no address, and `ServiceEvent` is non-exhaustive.
    pub(crate) fn from_mdns(event: mdns_sd::ServiceEvent) -> Option<Self> {
        match event {
            mdns_sd::ServiceEvent::ServiceResolved(resolved) => {
                Some(Self::Resolved(ServiceAdvert {
                    fullname: resolved.fullname.clone(),
                    port: resolved.port,
                    addresses: resolved
                        .addresses
                        .iter()
                        .map(|scoped| scoped.to_ip_addr())
                        .collect(),
                    txt: resolved
                        .txt_properties
                        .iter()
                        .map(|p| (p.key().to_ascii_lowercase(), p.val_str().to_string()))
                        .collect(),
                }))
            }
            mdns_sd::ServiceEvent::ServiceRemoved(_ty, fullname) => {
                Some(Self::Removed { fullname })
            }
            _ => None,
        }
    }
}
