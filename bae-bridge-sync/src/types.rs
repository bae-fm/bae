//! The records and enums the sync calls hand the apps.

use bae_bridge_shared::{remote_records, BridgeCountLabel};

uniffi::use_remote_type!(bae_bridge_shared::BridgeCountLabel);

bae_bridge_sync_records!(remote_records);

mod copy_reset;
mod storage;
mod sync_activity;
mod sync_config;

pub use copy_reset::*;
pub use storage::*;
pub use sync_activity::*;
pub use sync_config::*;
