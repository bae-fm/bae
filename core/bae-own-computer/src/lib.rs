//! A library that a person's own computer keeps.
//!
//! On each device, [`LocalNetwork`] finds the computer on the local network for
//! coven, which connects to it. On the computer itself, [`Keeping`] serves the
//! library's storage to the library's other devices while the library is open,
//! on the network, the port and the external address the person chose
//! ([`ServingPreferences`]), and announces the computer on the local network.
//! Where no address of the computer answers, bae's relay carries a device's
//! connection, and a phone vouches for the computer there with its
//! [`PhoneKey`].

mod finder;
#[cfg(desktop)]
mod keeping;
mod local_network;
#[cfg(desktop)]
mod originals;
mod phone_key;
#[cfg(desktop)]
mod preferences;
#[cfg(desktop)]
mod serving;
#[cfg(all(desktop, any(test, feature = "test-utils")))]
pub mod test_fixtures;

#[cfg(desktop)]
pub use keeping::{KeepError, Keeping, KeptHere, KeptLibrary, Machine, Pause};
pub use local_network::{FrontSignal, LocalNetwork, MulticastLock, RefusalWatch};
pub use phone_key::{AttestError, AttestedKey, PhoneAttester, PhoneKey, SignError};
#[cfg(desktop)]
pub use preferences::{ServedNetwork, ServingPreferences, ServingPreferencesError, DEFAULT_PORT};
#[cfg(desktop)]
pub use serving::{Discovery, FirewallBlock, NotRunning, ServedAddress, ServingStatus};
