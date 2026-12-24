//! The grid as one layout pass laid it out, which answers where its cards,
//! headings and detail stand and what a scroll over it changes.

use std::sync::Arc;

use crate::{
    BridgeAlbumGridAnchor, BridgeAlbumGridArea, BridgeAlbumGridPose, BridgeAlbumGridReach,
    BridgeAlbumGridRect, BridgeAlbumGridRow, BridgeAlbumGridRows, BridgeAlbumGridSpan,
    BridgeAlbumGridStand,
};

/// What stands in a place of the rows: a card, named by its list position, an
/// artist's heading, named by its group, or the open album's detail under its
/// card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, uniffi::Enum)]
pub enum BridgeAlbumGridCell {
    Card { position: u64 },
    Heading { section: u32 },
    Detail { position: u64 },
}

#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct BridgeAlbumGridPlacedCell {
    pub cell: BridgeAlbumGridCell,
    pub frame: BridgeAlbumGridRect,
    /// The artist's section the cell stands in, none in the flat grid.
    pub section: Option<u32>,
    /// Where the cell starts the motion that the pass which built it begins;
    /// none outside such a pass, and for a card or heading that the drawn rows
    /// had no place for.
    pub from: Option<BridgeAlbumGridPose>,
}

/// What a scroll the person made changes.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct BridgeAlbumGridScrolled {
    /// The slot on top at the offset, none where no row is below it.
    pub anchor: Option<BridgeAlbumGridAnchor>,
    /// How far the heading collapses at the offset.
    pub collapse: f64,
    /// The span of the rows to build.
    pub built: BridgeAlbumGridSpan,
}

/// The artist whose heading has scrolled above the view's top.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct BridgeAlbumGridPinned {
    pub section: u32,
    /// The top of the next artist's heading, none for the last artist.
    pub next_top: Option<f64>,
}

#[derive(uniffi::Object)]
pub struct BridgeAlbumGridLaid {
    pub(crate) rows: BridgeAlbumGridRows,
    pub(crate) area: BridgeAlbumGridArea,
    pub(crate) reach: BridgeAlbumGridReach,
}

impl BridgeAlbumGridLaid {
    /// Where the grid settles nearest `offset`.
    pub(crate) fn stand(&self, offset: f64) -> BridgeAlbumGridStand {
        self.area.settle(offset, self.rows.content_height())
    }

    /// The cells of the row `index`, each at its place: a row of cards has a
    /// card for each of its positions, and a heading or the detail spans the
    /// row's width.
    fn row_cells(&self, index: usize) -> impl Iterator<Item = BridgeAlbumGridPlacedCell> {
        let metrics = self.rows.metrics();
        let row = self.rows.row(index).expect("a row of the rows");
        let (spanning, positions, section) = match row.kind {
            BridgeAlbumGridRow::Heading { section } => {
                let cell = BridgeAlbumGridCell::Heading { section: section as u32 };
                (Some(cell), 0..0, Some(section as u32))
            }
            BridgeAlbumGridRow::Detail { position } => {
                let cell = BridgeAlbumGridCell::Detail { position: position as u64 };
                (Some(cell), 0..0, self.rows.section_of(position))
            }
            BridgeAlbumGridRow::Cards { positions, section, .. } => {
                (None, positions, section.map(|section| section as u32))
            }
        };
        let (top, height, first) = (row.top, row.height, positions.start);
        let spanning = spanning.map(|cell| BridgeAlbumGridPlacedCell {
            cell,
            frame: BridgeAlbumGridRect {
                left: metrics.row_left,
                top,
                width: metrics.row_width,
                height,
            },
            section,
            from: None,
        });
        spanning.into_iter().chain(positions.map(move |position| BridgeAlbumGridPlacedCell {
            cell: BridgeAlbumGridCell::Card { position: position as u64 },
            frame: BridgeAlbumGridRect {
                left: metrics.card_left(position - first),
                top,
                width: metrics.card_width,
                height,
            },
            section,
            from: None,
        }))
    }

    /// The card the open album's detail stands under: the last of its row.
    pub(crate) fn card_above_detail(&self) -> Option<u64> {
        let above = self.rows.detail_index()?.checked_sub(1)?;
        match self.rows.row(above)?.kind {
            BridgeAlbumGridRow::Cards { positions, .. } => Some(positions.end as u64 - 1),
            BridgeAlbumGridRow::Heading { .. } | BridgeAlbumGridRow::Detail { .. } => None,
        }
    }

    /// The open album's detail at its place, none when the rows have none.
    pub(crate) fn detail(&self) -> Option<BridgeAlbumGridPlacedCell> {
        self.row_cells(self.rows.detail_index()?).next()
    }
}

#[uniffi::export]
impl BridgeAlbumGridLaid {
    /// The slot on top, the heading's collapse and the rows to build once the
    /// person has scrolled to `offset`.
    pub fn scrolled(&self, offset: f64) -> BridgeAlbumGridScrolled {
        let anchor = BridgeAlbumGridAnchor::on_top(&self.rows, offset);
        let anchored = anchor.and_then(|anchor| anchor.offset(&self.rows)).unwrap_or(offset);
        BridgeAlbumGridScrolled {
            anchor,
            collapse: self.stand(offset).collapse,
            built: self.area.built_span(self.stand(anchored), self.reach),
        }
    }

    /// Where the grid settles nearest `offset`: as far as the content's start
    /// and end allow, with the heading collapsed as far as that offset
    /// collapses it.
    pub fn settle(&self, offset: f64) -> BridgeAlbumGridStand {
        self.stand(offset)
    }

    /// Where the rows put `cell`, none when they don't have it.
    pub fn frame(&self, cell: BridgeAlbumGridCell) -> Option<BridgeAlbumGridRect> {
        let index = match cell {
            BridgeAlbumGridCell::Card { position } => {
                self.rows.row_for_position(position as usize)?
            }
            BridgeAlbumGridCell::Heading { section } => {
                self.rows.heading_index(section as usize)?
            }
            BridgeAlbumGridCell::Detail { .. } => self.rows.detail_index()?,
        };
        self.row_cells(index).find(|placed| placed.cell == cell).map(|placed| placed.frame)
    }

    /// The cells of the rows that reach into `span`.
    pub fn cells(&self, span: BridgeAlbumGridSpan) -> Vec<BridgeAlbumGridPlacedCell> {
        self.rows
            .visible_rows(span.top..span.bottom)
            .flat_map(|index| self.row_cells(index))
            .collect()
    }

    /// The artist whose heading starts above `offset`, none in the flat grid
    /// and before the first heading has.
    pub fn pinned(&self, offset: f64) -> Option<BridgeAlbumGridPinned> {
        let section = self.rows.headings_above(offset).checked_sub(1)?;
        Some(BridgeAlbumGridPinned {
            section: section as u32,
            next_top: self.rows.heading(section + 1).map(|row| row.top),
        })
    }

    /// Whether both lay the same rows out.
    pub fn same_rows(&self, other: Arc<BridgeAlbumGridLaid>) -> bool {
        self.rows == other.rows
    }
}
