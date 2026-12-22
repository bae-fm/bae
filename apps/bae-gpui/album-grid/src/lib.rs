//! The album grid, its motion and its pinned library heading.

mod layout;

pub use layout::{
    AlbumGridMetrics, AlbumGridRow, AlbumGridRowHeights, AlbumGridRows, PlacedAlbumGridRow,
};

mod tile;

pub use tile::GpuiAlbumTile;
