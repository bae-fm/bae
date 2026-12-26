//! The apps' interface to the Storage Manager, the transfer queues and saves.

use std::sync::Arc;

use bae_bridge_shared::OperationRuntime;

uniffi::setup_scaffolding!();
coven::records!();

#[macro_use]
extern crate bae_bridge_shared;
#[macro_use]
extern crate bae_mirror;

mod actions;
mod app_services;
mod feeds;
pub mod lists;
pub mod live_reads;
/// The measurements `tests/measure.rs` runs.
#[cfg(feature = "test-utils")]
pub mod measurements {
    pub use crate::reads::download_queue::cost::window_cost as download_window_cost;
    pub use crate::reads::storage_list::cost::storage_list_cost;
}
mod projections;
pub mod reads;
mod screens;
mod subscriptions;
mod types;

pub use app_services::TransfersServices;
pub use lists::{
    BridgeTransfersList, BridgeTransfersListCount, BridgeTransfersListCountExtra,
    BridgeTransfersListRows,
};
pub use screens::*;
pub use types::*;

/// The apps' transfer calls for one open library.
#[derive(uniffi::Object)]
pub struct BridgeTransfers {
    services: Arc<TransfersServices>,
    library: bae_app_base::OpenLibrary,
    runtime: OperationRuntime,
}

impl BridgeTransfers {
    /// Make the transfers object for a library on its runtime.
    pub fn new(
        services: Arc<TransfersServices>,
        library: bae_app_base::OpenLibrary,
        runtime: OperationRuntime,
    ) -> Arc<Self> {
        Arc::new(Self { services, library, runtime })
    }
}
