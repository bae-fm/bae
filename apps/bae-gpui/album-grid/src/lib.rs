//! The album grid, its motion and its pinned library heading.

mod layout;

mod anchor;
mod artist_group_heading;
mod detail_place;
mod grid;
mod library_heading;
mod motion;
mod place_reads;

pub use anchor::{
    AlbumGridAnchor, AlbumGridCarry, AlbumGridChange, AlbumGridLoaded, AlbumGridPlaced,
    AlbumGridSlot,
};
pub use artist_group_heading::GpuiArtistGroupHeading;
pub use detail_place::{AlbumGridDetailCard, AlbumGridDetailPlace};
pub use grid::{
    AlbumCardCommand, AlbumDrag, AlbumGridHost, AlbumGridList, AlbumGridListSlot, AlbumGridLook,
    AlbumGridScrolled, AlbumGridStores, AlbumTargets, GpuiAlbumGrid,
};
pub use library_heading::{GpuiLibraryHeading, GpuiLibraryViewTitle};
pub use motion::AlbumGridSpring;
pub use place_reads::{AlbumOrder, AlbumPlaceAnswer, AlbumPlaceReads, AlbumPlaceRequest};

pub use layout::{
    AlbumGridMetrics, AlbumGridRow, AlbumGridRowHeights, AlbumGridRows, PlacedAlbumGridRow,
};

mod tile;

pub use tile::GpuiAlbumTile;
pub(crate) use tile::TileLines;
