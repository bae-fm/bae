//! bae's members and each person's own data: who is in the library and on
//! which devices, the admin changes this device asked for, profiles, plays,
//! ratings and playlists, behind the `Membership` and `Profiles` owners.

pub mod admin_change;
pub mod collections;
pub mod history;
pub mod membership;
pub mod profiles;
pub mod synced;

#[cfg(any(test, feature = "test-utils"))]
pub mod test_fixtures;

pub use membership::Membership;
pub use profiles::Profiles;

include!(concat!(env!("OUT_DIR"), "/schema.rs"));
