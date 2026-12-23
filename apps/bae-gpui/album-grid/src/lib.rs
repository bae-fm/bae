//! The album grid, its motion and its pinned library heading.

mod layout;

mod anchor;
mod artist_group_heading;
mod grid;
mod library_heading;
mod place_reads;

pub use anchor::{AlbumGridAnchor, AlbumGridCarry, AlbumGridLoaded, AlbumGridSlot};
pub use artist_group_heading::GpuiArtistGroupHeading;
pub use grid::{
    AlbumDrag, AlbumGridList, AlbumGridListSlot, AlbumGridLook, AlbumGridScrolled, AlbumGridStores,
    GpuiAlbumGrid,
};
pub use library_heading::{GpuiLibraryHeading, GpuiLibraryViewTitle};
pub use place_reads::{AlbumPlaceAnswer, AlbumPlaceReads, AlbumPlaceRequest};

pub use layout::{
    AlbumGridMetrics, AlbumGridRow, AlbumGridRowHeights, AlbumGridRows, PlacedAlbumGridRow,
};

mod tile;

pub use tile::GpuiAlbumTile;
pub(crate) use tile::TileLines;
