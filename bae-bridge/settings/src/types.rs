//! The records and enums the settings screens show and send back.

use bae_bridge_shared::*;

bae_bridge_settings_records!(remote_records);

mod admin_change;
mod conversions;
mod device_stop;
mod device_storage;
mod discogs;
mod membership;
mod operation_rejection;
mod personal;
mod restore_code;
mod save_codec;
mod save_format;
mod save_name_pattern;
mod services;

pub use admin_change::*;
pub use device_stop::*;
pub use device_storage::*;
pub use discogs::*;
pub use membership::*;
pub use operation_rejection::*;
pub use personal::*;
pub use restore_code::*;
pub use save_codec::*;
pub use save_format::*;
pub use save_name_pattern::*;
pub use services::*;

#[cfg(test)]
#[path = "types/conversions_tests.rs"]
mod conversions_tests;
