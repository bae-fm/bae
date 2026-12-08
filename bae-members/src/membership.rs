//! Members and their devices, with permissions derived from coven's
//! membership, as db reads them from coven's views.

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
pub use restore_code::{entered, grouped, RestoreCodeShare};
pub mod fragments;
mod members;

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

/// A device that can still sync, and whether this device's person may remove
/// it. This device leaves by removing the library from it instead.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActiveDevice {
    pub id: coven::DeviceId,
    pub name: String,
    pub is_self: bool,
    pub can_remove: bool,
}

/// A device that lost access. Coven keeps its record for good, so it stays
/// listed under its person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormerDevice {
    pub id: coven::DeviceId,
    pub name: String,
    pub state: bae_store::FormerDeviceState,
}

/// A member with their devices split into those that can sync and those that
/// lost access, each list in device-id order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MembershipMember {
    pub id: coven::MemberId,
    pub role: coven::MemberRole,
    /// How they reach storage: on S3 the id of their key, which the person
    /// deletes in the provider's console when they remove the member. None
    /// for the library's creator until Set up storage records theirs.
    pub access: Option<coven::MemberAccess>,
    pub is_self: bool,
    pub can_remove: bool,
    pub active_devices: Vec<ActiveDevice>,
    pub former_devices: Vec<FormerDevice>,
    /// How many devices can sync for them.
    pub active_device_count: u32,
    /// How many of their devices lost access because someone removed them or
    /// a newer device replaced them.
    pub former_device_count: u32,
}

/// The library's members: everyone in it, and whether this device's person
/// is an admin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Members {
    pub members: Vec<MembershipMember>,
    pub self_is_admin: bool,
}

impl MembershipMember {
    /// Whether this device's person may remove a member: an admin may remove
    /// anyone but themself.
    pub(crate) fn removable(self_is_admin: bool, is_self: bool) -> bool {
        self_is_admin && !is_self
    }
}

impl ActiveDevice {
    /// Whether this device's person may remove a device: an admin any
    /// member's, a member their own, and never this device, which leaves by
    /// removing the library from it instead.
    pub(crate) fn removable(
        self_is_admin: bool,
        member_is_self: bool,
        device_is_self: bool,
    ) -> bool {
        (self_is_admin || member_is_self) && !device_is_self
    }
}

#[cfg(test)]
#[path = "membership_tests.rs"]
mod tests;
