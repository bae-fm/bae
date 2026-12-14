//! The records and enums Mac import hands the apps.

use bae_bridge_shared::*;
use url::Url;

// The records of this crate that contain these name types that the shared
// crate declares for uniffi.
uniffi::use_remote_type!(bae_bridge_shared::BridgeCountLabel);
uniffi::use_remote_type!(bae_bridge_shared::BridgeCreditLine);
uniffi::use_remote_type!(bae_bridge_shared::BridgeDurationClock);
uniffi::use_remote_type!(bae_bridge_shared::BridgeFactTerm);
uniffi::use_remote_type!(bae_bridge_shared::BridgeImageRef);
uniffi::use_remote_type!(bae_bridge_shared::BridgePersonLink);
uniffi::use_remote_type!(bae_bridge_shared::BridgeReleaseName);
uniffi::use_remote_type!(bae_bridge_shared::BridgeTermLabel);
uniffi::use_remote_type!(bae_bridge_shared::Url);

use bae_bridge_shared::remote_records;

bae_bridge_import_records!(remote_records);

mod conversion;
mod cover;
mod cover_image;
mod fast_value;
mod import;

pub use cover::*;
pub use cover_image::*;
pub use fast_value::*;
pub use import::*;

#[cfg(test)]
#[path = "types_tests.rs"]
mod tests;
