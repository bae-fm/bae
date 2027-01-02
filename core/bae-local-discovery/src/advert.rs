//! A service as a browse reports it, whichever transport found it.

use std::collections::HashMap;
use std::fmt;
use std::net::IpAddr;

/// A DNS-SD service type, such as `_http._tcp`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ServiceType(&'static str);

impl ServiceType {
    /// The type named `name`: its name and its protocol, with no domain.
    pub const fn new(name: &'static str) -> Self {
        Self(name)
    }

    /// The type as bae's own mDNS names it, in the local domain.
    #[cfg(not(system_bonjour))]
    pub(crate) fn in_local_domain(self) -> String {
        format!("{}.local.", self.0)
    }

    /// The type as the system's Bonjour service names it, with its trailing
    /// dot.
    #[cfg(any(system_bonjour, test))]
    pub(crate) fn with_dot(self) -> String {
        format!("{}.", self.0)
    }
}

impl fmt::Display for ServiceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// One resolved service: where it answers and what its TXT record says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceAdvert {
    /// The service's full name (`Den._http._tcp.local.`), which
    /// also names it when it goes away.
    pub fullname: String,
    pub port: u16,
    pub addresses: Vec<IpAddr>,
    /// The TXT record, with its keys in lower case.
    pub txt: HashMap<String, String>,
}

/// What a browse reports about one service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceChange {
    /// The service resolved, or resolved again with a new address or record.
    Resolved(ServiceAdvert),
    /// The service went away.
    Removed { fullname: String },
}

/// The changes one browsed service type reports, one per call: the next one,
/// waiting for it, or `None` once the browse has stopped.
pub type ChangeSource = Box<dyn FnMut() -> Option<ServiceChange> + Send>;

#[cfg(not(system_bonjour))]
impl ServiceChange {
    /// The change an mDNS event makes, or `None` for the events that make
    /// none: search lifecycle and the sighting of a service before it resolves
    /// carry no address, and `ServiceEvent` is non-exhaustive.
    pub(crate) fn from_mdns(event: mdns_sd::ServiceEvent) -> Option<Self> {
        match event {
            mdns_sd::ServiceEvent::ServiceResolved(resolved) => {
                Some(Self::Resolved(ServiceAdvert {
                    fullname: fullname(&resolved.fullname, &resolved.ty_domain),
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
            mdns_sd::ServiceEvent::ServiceRemoved(ty, escaped) => {
                Some(Self::Removed { fullname: fullname(&escaped, &ty) })
            }
            _ => None,
        }
    }
}

/// The full name of a service of the type `ty`, from the name `escaped` that
/// mdns-sd gives it. mdns-sd writes a backslash before a dot or a backslash in
/// the instance's own name, and the system's Bonjour service writes none.
#[cfg(not(system_bonjour))]
fn fullname(escaped: &str, ty: &str) -> String {
    format!("{}.{ty}", mdns_sd::instance_name_unescaped(escaped))
}

#[cfg(all(test, not(system_bonjour)))]
#[path = "advert_tests.rs"]
mod tests;
