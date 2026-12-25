//! The apps' interface to Mac import: the list of folders to import, what
//! identification finds for each, the pane that drafts a release from a
//! folder, and the calls that change them.

#[cfg(desktop)]
use std::sync::Arc;

#[cfg(desktop)]
use bae_bridge_shared::OperationRuntime;

uniffi::setup_scaffolding!();
#[cfg(desktop)]
coven::records!();

#[cfg(desktop)]
#[macro_use]
extern crate bae_bridge_shared;
#[cfg(desktop)]
#[macro_use]
extern crate bae_mirror;

#[cfg(desktop)]
mod app_services;
#[cfg(desktop)]
mod calls;
#[cfg(desktop)]
mod feeds;
#[cfg(desktop)]
pub mod lists;
#[cfg(desktop)]
pub mod live_reads;
#[cfg(desktop)]
mod projection;
#[cfg(desktop)]
pub mod reads;
#[cfg(desktop)]
mod screens;
#[cfg(desktop)]
mod subscriptions;
#[cfg(desktop)]
mod types;

#[cfg(desktop)]
pub use app_services::{ImportServices, SelectedCandidate, SelectedRows, SelectionActionFailure};
#[cfg(desktop)]
pub use lists::BridgeImportListCount;
#[cfg(desktop)]
pub use screens::*;
#[cfg(desktop)]
pub use types::*;

/// The apps' Mac import calls for one open library.
#[cfg(desktop)]
#[derive(uniffi::Object)]
pub struct BridgeImport {
    services: Arc<ImportServices>,
    library: bae_app_base::OpenLibrary,
    runtime: OperationRuntime,
}

#[cfg(desktop)]
impl BridgeImport {
    /// Make the import object for a library on its runtime.
    pub fn new(
        services: Arc<ImportServices>,
        library: bae_app_base::OpenLibrary,
        runtime: OperationRuntime,
    ) -> Arc<Self> {
        Arc::new(Self { services, library, runtime })
    }
}

#[cfg(all(test, desktop))]
#[path = "calls_tests.rs"]
mod calls_tests;
