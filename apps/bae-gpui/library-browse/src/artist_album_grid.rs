use std::ops::Range;

use bae_gpui_bae_kit::theme::ThemeSpace;
use gpui::{div, px, AnyElement, IntoElement, ParentElement, Pixels, Styled};

const MINIMUM_TILE: Pixels = px(140.);

/// The width over height of the cell of an album the caller has not loaded.
const PLACEHOLDER_ASPECT: f32 = 0.75;

/// The layout of a person page's album tiles at one width: rows of equal
/// cells, with a group gap between them. The caller puts the same gap between
/// two rows.
#[derive(Clone, Copy)]
pub struct GpuiArtistAlbumGrid {
    columns: usize,
}

impl GpuiArtistAlbumGrid {
    pub fn new(width: Pixels) -> Self {
        let columns = ((width + ThemeSpace::GROUP) / (MINIMUM_TILE + ThemeSpace::GROUP)).floor();
        Self { columns: columns.max(1.) as usize }
    }

    /// The grid of a row that holds `columns` tiles.
    pub(crate) fn with_columns(columns: usize) -> Self {
        Self { columns }
    }

    pub fn columns(self) -> usize {
        self.columns
    }

    /// The widest a tile grows while a row holds this many: the side each
    /// cover decodes at, so that a resize within one column count decodes no
    /// cover again.
    pub fn widest_tile(self) -> Pixels {
        let columns = self.columns as f32;
        (MINIMUM_TILE * (columns + 1.) + ThemeSpace::GROUP) / columns
    }

    /// The number of tile rows that `albums` albums take.
    pub fn rows(self, albums: usize) -> usize {
        albums.div_ceil(self.columns)
    }

    /// The positions of the albums in the tile rows `rows`, of `albums` albums.
    pub fn positions(self, rows: Range<usize>, albums: usize) -> Range<usize> {
        let position = |row: usize| row.saturating_mul(self.columns).min(albums);
        position(rows.start)..position(rows.end)
    }

    /// The tile row `row` of `albums` albums. `cell` draws the album at a
    /// position, or gives `None` while the caller has not loaded it.
    pub fn row(
        self,
        row: usize,
        albums: usize,
        mut cell: impl FnMut(usize) -> Option<AnyElement>,
    ) -> AnyElement {
        let positions = self.positions(row..row + 1, albums);
        let empty = self.columns - positions.len();
        let slot = || div().flex_1().min_w_0();
        div()
            .w_full()
            .flex()
            .items_start()
            .gap(ThemeSpace::GROUP)
            .children(positions.map(|position| {
                slot().child(cell(position).unwrap_or_else(|| {
                    div().w_full().aspect_ratio(PLACEHOLDER_ASPECT).into_any_element()
                }))
            }))
            .children((0..empty).map(|_| slot()))
            .into_any_element()
    }
}
