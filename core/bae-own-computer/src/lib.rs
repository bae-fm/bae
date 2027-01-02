//! A library that a person's own computer keeps.
//!
//! On each device, [`LocalNetwork`] finds the computer on the local network for
//! coven, which connects to it. On the computer itself, [`Keeping`] serves the
//! library's storage to the library's other devices while the library is open,
//! on the network, the port and the external address the person chose
//! ([`ServingPreferences`]), and announces the computer on the local network.

mod finder;
#[cfg(desktop)]
mod keeping;
mod local_network;
#[cfg(desktop)]
mod originals;
#[cfg(desktop)]
mod preferences;
#[cfg(desktop)]
mod serving;
#[cfg(all(desktop, any(test, feature = "test-utils")))]
pub mod test_fixtures;

#[cfg(desktop)]
pub use keeping::{KeepError, Keeping, KeptHere, KeptLibrary, Machine, Pause};
pub use local_network::{FrontSignal, LocalNetwork, MulticastLock, RefusalWatch};
#[cfg(desktop)]
pub use preferences::{ServedNetwork, ServingPreferences, ServingPreferencesError, DEFAULT_PORT};
#[cfg(desktop)]
pub use serving::{Discovery, FirewallBlock, NotRunning, ServedAddress, ServingStatus};
