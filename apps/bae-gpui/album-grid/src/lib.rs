//! The album grid, its motion and its pinned library heading.

mod artist_group_heading;
mod grid;
mod heading_beside_pane;
mod library_heading;
mod motion;
mod place_reads;

pub use artist_group_heading::GpuiArtistGroupHeading;
pub use grid::{
    detail_back, detail_border, AlbumCardCommand, AlbumDrag, AlbumGridHeading, AlbumGridHost,
    AlbumGridList, AlbumGridListSlot, AlbumGridLook, AlbumGridStores, AlbumTargets, GpuiAlbumGrid,
};
pub use heading_beside_pane::GpuiHeadingBesidePane;
pub use library_heading::{
    GpuiHeadingControls, GpuiHeadingControlsShape, GpuiLibraryHeading, GpuiLibraryViewTitle,
};
pub use place_reads::{AlbumOrder, AlbumPlaceAnswer, AlbumPlaceReads, AlbumPlaceRequest};

mod tile;

pub use tile::GpuiAlbumTile;
pub(crate) use tile::TileLines;
