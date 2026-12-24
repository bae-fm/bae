//! What a change of layout moves on a spring: where each cell the pass builds
//! starts, and where the cells that leave the view go.

use std::{collections::HashSet, sync::Arc};
use tracing::error;

use crate::{
    BridgeAlbumGridCell, BridgeAlbumGridChange, BridgeAlbumGridLaid, BridgeAlbumGridPlacedCell,
    BridgeAlbumGridRect, BridgeAlbumGridSpan, BridgeAlbumGridSpring,
};

/// A cell's frame and opacity at one end of a motion.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct BridgeAlbumGridPose {
    pub frame: BridgeAlbumGridRect,
    pub opacity: f64,
}

impl BridgeAlbumGridPose {
    fn shown(frame: BridgeAlbumGridRect) -> Self {
        Self { frame, opacity: 1. }
    }

    /// A detail that is closed where `frame` starts.
    fn closed(frame: BridgeAlbumGridRect, opacity: f64) -> Self {
        Self { frame: BridgeAlbumGridRect { height: 0., ..frame }, opacity }
    }
}

/// What an app drew before a change, and what only the app knows of the
/// change: which album shows where.
#[derive(uniffi::Record)]
pub struct BridgeAlbumGridBefore {
    /// The grid as it was laid out.
    pub laid: Arc<BridgeAlbumGridLaid>,
    /// The scroll offset then.
    pub offset: f64,
    /// The span of those rows that the view showed.
    pub shown: BridgeAlbumGridSpan,
    pub change: BridgeAlbumGridChange,
    pub side_pane_moved: bool,
    /// A detail has opened or closed, or shows another album.
    pub detail_switched: bool,
    /// Where the slot that now takes the open detail stood in those rows, none
    /// when that slot did not stand.
    pub detail_stood: Option<BridgeAlbumGridRect>,
}

/// A change the grid moves through on a spring.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BridgeAlbumGridMotion {
    pub spring: BridgeAlbumGridSpring,
    /// How far the change moves the scroll offset. A place of the drawn rows
    /// moves as far to stay where the screen showed it.
    pub scrolled: f64,
    /// Where the cells that the drawn view showed go, when the pass builds
    /// them no more, and where a drawn detail that the change takes away
    /// closes.
    pub leaving: Vec<BridgeAlbumGridLeaving>,
}

#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct BridgeAlbumGridLeaving {
    /// The cell as the drawn rows name it.
    pub cell: BridgeAlbumGridCell,
    pub from: BridgeAlbumGridPose,
    pub to: BridgeAlbumGridPose,
}

impl BridgeAlbumGridBefore {
    /// The motion from the drawn grid to `after`, which stands at `offset` and
    /// builds `cells`, with where each of those cells starts put on it; none
    /// when the change shows at once.
    pub(crate) fn motion(
        &self,
        after: &BridgeAlbumGridLaid,
        offset: f64,
        cells: &mut [BridgeAlbumGridPlacedCell],
    ) -> Option<BridgeAlbumGridMotion> {
        let spring = BridgeAlbumGridSpring::for_change(
            &self.laid.rows,
            &after.rows,
            self.change,
            self.side_pane_moved,
            self.detail_switched,
        )?;
        let scrolled = offset - self.offset;
        let moved =
            |frame: BridgeAlbumGridRect| BridgeAlbumGridRect { top: frame.top + scrolled, ..frame };
        for placed in cells.iter_mut() {
            placed.from = match placed.cell {
                BridgeAlbumGridCell::Detail { .. } => Some(match self.detail_stood.map(moved) {
                    Some(stood) if stood.height >= 1. => BridgeAlbumGridPose::shown(stood),
                    // A detail that stood at no height, as one still closing
                    // does, or that did not stand, opens at the top it ends
                    // at, and fades in when it is new.
                    stood => BridgeAlbumGridPose::closed(
                        placed.frame,
                        if stood.is_some() { 1. } else { 0. },
                    ),
                }),
                BridgeAlbumGridCell::Card { .. } | BridgeAlbumGridCell::Heading { .. } => {
                    self.laid.frame(placed.cell).map(moved).map(BridgeAlbumGridPose::shown)
                }
            };
        }
        let built: HashSet<_> = cells.iter().map(|placed| placed.cell).collect();
        // The open detail stays the same one through a change that switches no
        // detail, whatever position its card has.
        let staying = after.detail().filter(|_| !self.detail_switched);
        let detail_built =
            built.iter().any(|cell| matches!(cell, BridgeAlbumGridCell::Detail { .. }));
        let leaving = self
            .laid
            .cells(self.shown)
            .into_iter()
            .filter_map(|drawn| {
                let from = moved(drawn.frame);
                let to = match drawn.cell {
                    BridgeAlbumGridCell::Detail { .. } => match staying {
                        Some(_) if detail_built => return None,
                        Some(now) => BridgeAlbumGridPose::shown(now.frame),
                        // The detail closes under its card's row, which may
                        // move, and else where it stood.
                        None => {
                            let top =
                                self.row_move(after).map_or(from.top, |by| drawn.frame.top + by);
                            let closing = BridgeAlbumGridRect { top, ..drawn.frame };
                            BridgeAlbumGridPose::closed(closing, 0.)
                        }
                    },
                    BridgeAlbumGridCell::Card { .. } | BridgeAlbumGridCell::Heading { .. } => {
                        // A place names the same album or artist only while
                        // the list is unchanged. Albums that come or go move
                        // to their places at once.
                        if self.change != BridgeAlbumGridChange::Same || built.contains(&drawn.cell)
                        {
                            return None;
                        }
                        BridgeAlbumGridPose::shown(kept_frame(after, drawn.cell)?)
                    }
                };
                Some(BridgeAlbumGridLeaving {
                    cell: drawn.cell,
                    from: BridgeAlbumGridPose::shown(from),
                    to,
                })
            })
            .collect();
        Some(BridgeAlbumGridMotion { spring, scrolled, leaving })
    }

    /// How far the change moves the row that the drawn detail stood under; none
    /// when albums come or go or the list takes another order, since the card's
    /// position may then name another album, or when `after`'s rows have no
    /// card there.
    fn row_move(&self, after: &BridgeAlbumGridLaid) -> Option<f64> {
        if self.change != BridgeAlbumGridChange::Same {
            return None;
        }
        let Some(position) = self.laid.card_above_detail() else {
            error!("the album grid's drawn detail stands under no card");
            return None;
        };
        let card = BridgeAlbumGridCell::Card { position };
        Some(kept_frame(after, card)?.top - kept_frame(&self.laid, card)?.top)
    }
}

/// Where `laid` has `cell`, which it must: the list is unchanged, so the rows
/// drawn before the change and after it have the same cards and headings. Rows
/// without it are a bug, which is logged.
fn kept_frame(
    laid: &BridgeAlbumGridLaid,
    cell: BridgeAlbumGridCell,
) -> Option<BridgeAlbumGridRect> {
    let frame = laid.frame(cell);
    if frame.is_none() {
        error!("the album grid's rows of an unchanged list have no place for {cell:?}");
    }
    frame
}
