//! The apps' interface to playlists: the playlist lists and page, and the
//! calls that make, change and play a playlist.

use std::sync::Arc;

use bae_app_base::OpenLibrary;
use bae_bridge_shared::{BridgeError, OperationRuntime};

uniffi::setup_scaffolding!();
coven::records!();

#[macro_use]
extern crate bae_bridge_shared;
#[macro_use]
extern crate bae_mirror;

mod actions;
mod play;
pub mod reads;
mod screens;
mod subscriptions;
mod types;

pub use screens::*;
pub use types::*;

/// The id the app names a playlist or one of its entries by.
pub(crate) fn parsed(id: &str) -> Result<uuid::Uuid, BridgeError> {
    id.parse().map_err(BridgeError::config)
}

/// The apps' playlist calls for one open library.
#[derive(uniffi::Object)]
pub struct BridgePlaylists {
    library: OpenLibrary,
    runtime: OperationRuntime,
}

impl BridgePlaylists {
    /// Make the playlists object for a library on its runtime.
    pub fn new(library: OpenLibrary, runtime: OperationRuntime) -> Arc<Self> {
        Arc::new(Self { library, runtime })
    }
}
