//! The tiles the viewer zooms a picture from, on every platform.

/// A picture's tiles, which the viewer zooms it from: its levels, the
/// picture's own size first and each one half the one before it, down to the
/// first that fits one tile. Each tile is `tile_edge` pixels square, except
/// at a level's right and bottom edges, where it is cut short.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgePictureTiles {
    pub tile_edge: u32,
    pub levels: Vec<BridgeTileLevel>,
}

/// One zoom level of a picture's tiles: its size in pixels, and how many
/// tiles across and down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeTileLevel {
    pub width: u32,
    pub height: u32,
    pub columns: u32,
    pub rows: u32,
}

impl BridgePictureTiles {
    pub(crate) fn from_core(pyramid: bae_pictures::tiles::Pyramid) -> Self {
        Self {
            tile_edge: bae_pictures::tiles::TILE_EDGE,
            levels: pyramid
                .levels()
                .into_iter()
                .map(|level| BridgeTileLevel {
                    width: level.width,
                    height: level.height,
                    columns: level.columns,
                    rows: level.rows,
                })
                .collect(),
        }
    }
}
