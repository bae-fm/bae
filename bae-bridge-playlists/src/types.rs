//! The records and enums the playlist calls hand the apps.

pub(crate) use bae_bridge_shared::BridgeListedTrack;
use bae_bridge_shared::{remote_records, BridgeCountLabel, BridgeImageRef};

uniffi::use_remote_type!(bae_bridge_shared::BridgeCountLabel);
uniffi::use_remote_type!(bae_bridge_shared::BridgeImageRef);
uniffi::use_remote_type!(bae_bridge_shared::BridgeListedTrack);

bae_bridge_playlists_records!(remote_records);

mod cover;
mod places;
mod sharing;

pub use cover::*;
pub use places::*;
pub use sharing::*;
