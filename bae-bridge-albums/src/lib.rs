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
pub mod reads;
mod screens;
mod subscriptions;
mod types;

pub use app_services::AlbumsServices;
pub use lists::{
    BridgeAlbumsList, BridgeAlbumsListCount, BridgeAlbumsListCountExtra, BridgeAlbumsListRows,
    BridgeAlbumsPagedList,
};
pub use reads::album_grid::album_track_ids_in_browse_order;
pub use screens::*;
pub use types::*;

#[derive(uniffi::Object)]
pub struct BridgeAlbums {
    services: Arc<AlbumsServices>,
    runtime: OperationRuntime,
}

impl AlbumsServices {
    /// Make an interface handle on this library's album services.
    pub fn bridge_handle(self: &Arc<Self>, runtime: OperationRuntime) -> Arc<BridgeAlbums> {
        Arc::new(BridgeAlbums { services: self.clone(), runtime })
    }
}
