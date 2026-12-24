//! One layout pass of a grid: its rows from what the app measured, the slot it
//! keeps on top, and where the scroll and the heading stand.

use std::sync::Arc;

use crate::{
    anchor::first_of_row, BridgeAlbumGridAnchor, BridgeAlbumGridArea, BridgeAlbumGridBefore,
    BridgeAlbumGridLaid, BridgeAlbumGridList, BridgeAlbumGridMetrics, BridgeAlbumGridMotion,
    BridgeAlbumGridPlacedCell, BridgeAlbumGridReach, BridgeAlbumGridRowHeights,
    BridgeAlbumGridSlot, BridgeAlbumGridSpan, BridgeAlbumGridStand,
};

/// The open album's detail: the list position of its card and the height the
/// app measured, which is more than zero.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct BridgeAlbumGridOpenDetail {
    pub position: u64,
    pub height: f64,
}

/// What an app measured of its grid.
#[derive(Clone, Copy, Debug, uniffi::Record)]
pub struct BridgeAlbumGridMeasures {
    /// The columns, as many as the list's.
    pub metrics: BridgeAlbumGridMetrics,
    pub heights: BridgeAlbumGridRowHeights,
    pub detail: Option<BridgeAlbumGridOpenDetail>,
    pub area: BridgeAlbumGridArea,
    pub reach: BridgeAlbumGridReach,
}

/// The slot an app keeps on top, as a layout pass takes it.
#[derive(Clone, Copy, Debug, uniffi::Enum)]
pub enum BridgeAlbumGridStateAnchor {
    /// The anchor stays on its slot.
    Stays(BridgeAlbumGridAnchor),
    /// The anchor is on the card at `position`, which has just come into
    /// another list, and takes the first card of its row, `delta` points past
    /// the row's top.
    TakesRowStart { position: u64, delta: f64 },
}

/// What an app keeps of its grid on screen.
#[derive(Clone, Copy, Debug, uniffi::Record)]
pub struct BridgeAlbumGridState {
    pub anchor: Option<BridgeAlbumGridStateAnchor>,
    pub offset: f64,
}

#[derive(uniffi::Record)]
pub struct BridgeAlbumGridPass {
    pub laid: Arc<BridgeAlbumGridLaid>,
    /// The state's anchor, on the first card of its row when it takes that.
    pub anchor: Option<BridgeAlbumGridAnchor>,
    /// The height of the rows with the space under them.
    pub content_height: f64,
    /// Where the grid stands with the anchor where it was on screen, or at the
    /// state's offset when the rows have no place for the anchor.
    pub anchored: BridgeAlbumGridStand,
    /// Where the grid stands at the state's offset.
    pub resting: BridgeAlbumGridStand,
    /// The span of the rows to build.
    pub built: BridgeAlbumGridSpan,
    /// The cells of the rows that reach into that span.
    pub cells: Vec<BridgeAlbumGridPlacedCell>,
    /// The motion from what the app drew before a change, which ends where the
    /// grid stands anchored; none when the pass shows at once.
    pub motion: Option<BridgeAlbumGridMotion>,
}

#[uniffi::export]
impl BridgeAlbumGridList {
    pub fn pass(
        &self,
        measures: BridgeAlbumGridMeasures,
        state: BridgeAlbumGridState,
        before: Option<BridgeAlbumGridBefore>,
    ) -> BridgeAlbumGridPass {
        let detail = measures.detail.map(|detail| (detail.position as usize, detail.height));
        let rows = self.rows(measures.metrics, measures.heights).with_detail(detail);
        let anchor = state.anchor.map(|anchor| match anchor {
            BridgeAlbumGridStateAnchor::Stays(anchor) => anchor,
            BridgeAlbumGridStateAnchor::TakesRowStart { position, delta } => {
                let first = first_of_row(&rows, position as usize);
                BridgeAlbumGridAnchor { slot: BridgeAlbumGridSlot::Card(first as u64), delta }
            }
        });
        let content_height = rows.content_height();
        let laid = BridgeAlbumGridLaid { rows, area: measures.area, reach: measures.reach };
        let anchored_offset = anchor.and_then(|anchor| anchor.offset(&laid.rows));
        let anchored = laid.stand(anchored_offset.unwrap_or(state.offset));
        let built = laid.area.built_span(anchored, laid.reach);
        let mut cells = laid.cells(built);
        let motion = before.and_then(|before| before.motion(&laid, anchored.offset, &mut cells));
        BridgeAlbumGridPass {
            resting: laid.stand(state.offset),
            anchor,
            content_height,
            anchored,
            built,
            cells,
            motion,
            laid: Arc::new(laid),
        }
    }
}
