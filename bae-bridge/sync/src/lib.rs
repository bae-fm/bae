//! The apps' interface to sync: what sync is doing, the activity indicator
//! and the Activity panel's transfer lines, and the calls that set up and
//! sign in to the library's storage.

use std::sync::Arc;

use bae_app_base::OpenLibrary;
use bae_bridge_shared::OperationRuntime;

uniffi::setup_scaffolding!();
coven::records!();

#[macro_use]
extern crate bae_bridge_shared;
#[macro_use]
extern crate bae_mirror;

pub mod reads;
mod screens;
mod status;
mod storage;
mod types;

pub use screens::*;
pub use types::*;

/// The apps' sync and storage calls for one open library.
#[derive(uniffi::Object)]
pub struct BridgeSync {
    library: OpenLibrary,
    runtime: OperationRuntime,
}

impl BridgeSync {
    /// Make the sync object for a library on its runtime.
    pub fn new(library: OpenLibrary, runtime: OperationRuntime) -> Arc<Self> {
        Arc::new(Self { library, runtime })
    }
}
