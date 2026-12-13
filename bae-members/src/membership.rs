//! The library's members and their devices, the invites this device has open
//! and the admin changes it asks for, over coven's membership.

use bae_store::WriteContext;
use bae_store::{DbError, Store};

mod adding_device;
mod admin_operations;
mod devices;
mod invite_shown;
mod restore_code;
pub use adding_device::AddingDevice;
pub use admin_operations::{InviteError, RefusedInviteDismissError};
pub use devices::{DeviceCutOff, DeviceError, DeviceRemoval, WAITING_SCREEN_CHECK_INTERVAL};
pub use invite_shown::{invite_shown, InviteProgress, InviteShown};
pub use restore_code::{
    entered, grouped, grouped_code_positions, GroupedCodePositions, RestoreCodeShare,
};
pub mod fragments;
mod members;
#[cfg(any(test, feature = "test-utils"))]
pub mod test_fixtures;
#[cfg(any(test, feature = "test-utils"))]
pub use members::{InviteOperation, RegisteredDevice};

/// The library's members and the admin changes this device asks for, over the
/// store.
#[derive(Clone)]
pub struct Membership {
    store: Store,
}

impl std::fmt::Debug for Membership {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Membership").finish_non_exhaustive()
    }
}

impl Membership {
    pub fn new(store: Store) -> Self {
        Membership { store }
    }
}
