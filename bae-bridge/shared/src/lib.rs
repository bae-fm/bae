//! What every area of the apps' interface uses: the error the calls fail with,
//! the runtime they run on, the pulls a screen's reads answer through (reads,
//! detail reads, list views and fast value streams), and the records that
//! several areas hand the apps.

uniffi::setup_scaffolding!();
coven::records!();

#[macro_use]
extern crate bae_mirror;

mod cancellation;
#[cfg(desktop)]
mod catalog_apply;
mod detail;
#[macro_use]
pub mod fast_value_stream;
mod forward;
pub mod from_app;
pub mod host_calls;
pub mod lists;
pub mod live_reads;
mod oauth;
mod operation_runtime;
pub mod reads;
#[cfg(desktop)]
mod release_save;
mod screens;
mod setup_state;
#[cfg(test)]
mod test_queries;
pub mod track_lists;
mod types;
mod watched_values;

pub use cancellation::{BridgeCancellation, CancelOnDrop};
#[cfg(desktop)]
pub use catalog_apply::{catalog_apply_steps, BridgeCatalogApply, CatalogApplyStepSubscription};
pub use detail::DetailValue;
pub use oauth::{BridgeDropboxAccess, BridgeOAuthAccess};
pub use operation_runtime::{OperationRuntime, PullRuntime};
#[cfg(desktop)]
pub use release_save::{BridgeReleaseSave, ReleaseSaveWaitSubscription};
pub use screens::PulledRead;
pub use setup_state::{SetupStateWatch, SetupStateWriter, SetupStates};
pub use types::*;
pub use watched_values::{WatchEnded, WatchedValues};
