//! The apps' interface to the album grid, browse lists, album pages and release details.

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
mod lists;
pub mod live_reads;
/// The measurements `tests/measure.rs` runs.
#[cfg(feature = "test-utils")]
pub mod measurements {
    pub use crate::reads::list_window_cost::window_cost;
}
pub mod reads;
mod screens;
mod subscriptions;
mod types;

pub use app_services::AlbumsServices;
pub use lists::{
    BridgeAlbumCard, BridgeAlbumMarkedRow, BridgeAlbumWindowRow, BridgeAlbumsList,
    BridgeAlbumsListCount, BridgeAlbumsListCountExtra, BridgeAlbumsListRows, BridgeAlbumsPagedList,
};
pub use reads::album_grid::album_track_ids_in_browse_order;
pub use screens::*;
pub use types::*;

#[derive(uniffi::Object)]
pub struct BridgeAlbums {
    services: Arc<AlbumsServices>,
    library: bae_app_base::OpenLibrary,
    runtime: OperationRuntime,
}

impl BridgeAlbums {
    /// Make the albums object for a library on its runtime.
    pub fn new(
        services: Arc<AlbumsServices>,
        library: bae_app_base::OpenLibrary,
        runtime: OperationRuntime,
    ) -> Arc<Self> {
        Arc::new(Self { services, library, runtime })
    }
}
