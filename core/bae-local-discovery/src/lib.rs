//! Finding services on the local network, and announcing a computer of the
//! person's there.
//!
//! [`ServiceBrowser`] browses for service types its caller names, and reports
//! each service as it comes, changes and goes. It knows no kind of service:
//! what a service's record means is the caller's to read.
//!
//! [`Announcement`] says on the local network that a computer is there, under
//! a hash of its public key ([`KeyHash`]), and [`KeySearch`] finds the
//! addresses of the computer with one hash. The hash is the whole of what an
//! announcement says besides the port and the addresses. The names in it come
//! from the hash too, so a stranger on the network learns no name of the
//! computer, the person or the library.
//!
//! # Transports
//!
//! bae runs its own mDNS (`mdns-sd`), except on iOS without the multicast
//! networking entitlement, where it browses through the system's Bonjour
//! service (`system_bonjour`, set by `build.rs`). Both report
//! [`ServiceChange`]s, so what a caller makes of a service doesn't depend on
//! the transport. Announcing is the desktop's alone.
//!
//! # Failures
//!
//! A start returns why it failed. A browse, a search and an announcement can
//! also end later by themselves. Each says so through its handle, a browse and
//! a search after they have reported what they found as gone, and their caller
//! starts them again.
//!
//! mDNS tells nobody that the system refused to send. An announcement sends
//! once itself as it starts, and fails when it can't, with an error of its own
//! when macOS doesn't let bae use the local network
//! ([`TransportError::NotAllowed`]). A search sends once too, and says so
//! ([`KeySearch::not_allowed`]) and goes on. A browse doesn't: while the person
//! hasn't let bae use the local network, both find nothing. bae's own mDNS waits twice as long after each query it sends, up
//! to an hour, so a browse that runs when the person allows it can go on
//! finding nothing for that long. The system tells nobody that the person allowed it, so
//! the caller starts a browse or a search again when they may have, such as
//! when they come back to bae.
//!
//! # Android
//!
//! Android drops multicast packets unless the app holds a
//! `WifiManager.MulticastLock`. The caller has the app take one before it
//! starts a browse or a search, and release it after the end. Without the lock
//! a browse starts and finds nothing.

mod advert;
#[cfg(desktop)]
mod announcement;
#[cfg(any(system_bonjour, test))]
mod bonjour;
mod key_hash;
mod key_search;
#[cfg(all(test, desktop))]
#[path = "key_search_tests.rs"]
mod key_search_tests;
#[cfg(not(system_bonjour))]
mod mdns;
mod transport;

pub use advert::{ChangeSource, ServiceAdvert, ServiceChange, ServiceType};
#[cfg(desktop)]
pub use announcement::{AnnounceError, Announcement};
#[cfg(system_bonjour)]
pub use bonjour::BonjourBrowse as ServiceBrowser;
pub use key_hash::KeyHash;
pub use key_search::{KeySearch, SearchEnded};
#[cfg(not(system_bonjour))]
pub use mdns::MdnsBrowse as ServiceBrowser;
#[cfg(not(system_bonjour))]
pub use transport::{Interfaces, MdnsPort};
pub use transport::{Transport, TransportError};

#[cfg(all(test, desktop))]
mod test_network;
