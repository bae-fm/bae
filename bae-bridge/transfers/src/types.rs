//! The transfers area's records and enums, and the names its reads take from
//! the shared crate.

pub(crate) use bae_bridge_shared::{
    BridgeAlbum, BridgeCountLabel, BridgeCreditLine, BridgeFactTerm, BridgeImageRef,
    BridgeQueueWait, BridgeReleaseStorageAction, BridgeStorageRowStatus, BridgeUploadQueueWait,
};

#[cfg(desktop)]
pub(crate) use bae_bridge_shared::{BridgePendingWait, BridgeReleaseUpload, BridgeTransferCount};

#[cfg(test)]
pub(crate) use bae_bridge_shared::{BridgeDownloadEntryStep, BridgePausedBy, BridgeUploadStep};

// The records of the area that contain these name types that the shared crate
// declares for uniffi.
uniffi::use_remote_type!(bae_bridge_shared::BridgeCountLabel);
uniffi::use_remote_type!(bae_bridge_shared::BridgeCreditLine);
uniffi::use_remote_type!(bae_bridge_shared::BridgeFactTerm);
uniffi::use_remote_type!(bae_bridge_shared::BridgeImageRef);

mod events_and_transfers;
mod release_summary;
mod storage;
#[cfg(desktop)]
mod storage_inspector;

pub use events_and_transfers::*;
pub use release_summary::*;
pub use storage::*;
#[cfg(desktop)]
pub use storage_inspector::*;

use bae_bridge_shared::remote_records;

bae_bridge_transfers_records!(remote_records);
