//! Finding Cast and AirPlay receivers through the system's Bonjour service
//! (`dns_sd`), for the builds that cannot run bae's own mDNS browse.
//!
//! [`table`] turns Bonjour's answers into the [`ServiceChange`]s discovery
//! reads, and runs on every host. [`ffi`] makes the `dns_sd` calls and feeds the
//! table, and exists only where the system's Bonjour is the transport.
//!
//! [`ServiceChange`]: crate::renderer::advert::ServiceChange

#[cfg(system_bonjour)]
mod ffi;
pub(crate) mod table;

#[cfg(system_bonjour)]
pub(crate) use ffi::BonjourBrowse;
