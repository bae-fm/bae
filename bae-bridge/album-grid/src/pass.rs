//! One layout pass of a grid: its rows from what the app measured, the slot it
//! keeps on top, and where the scroll and the heading stand.

use std::sync::Arc;

use crate::{
    BridgeAlbumGridAnchor, BridgeAlbumGridArea, BridgeAlbumGridBefore, BridgeAlbumGridLaid,
    BridgeAlbumGridList, BridgeAlbumGridMetrics, BridgeAlbumGridMotion, BridgeAlbumGridPlacedCell,
    BridgeAlbumGridReach, BridgeAlbumGridRowHeights, BridgeAlbumGridRows, BridgeAlbumGridSpan,
    BridgeAlbumGridStand,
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

impl BridgeAlbumGridMeasures {
    /// The rows of `list` as the measures lay them out, the open detail among
    /// them.
    pub(crate) fn rows(&self, list: &BridgeAlbumGridList) -> BridgeAlbumGridRows {
        let detail = self.detail.map(|detail| (detail.position as usize, detail.height));
        list.rows(self.metrics, self.heights).with_detail(detail)
    }
}

/// What an app keeps of its grid on screen.
#[derive(Clone, Copy, Debug, uniffi::Record)]
pub struct BridgeAlbumGridState {
    pub anchor: Option<BridgeAlbumGridAnchor>,
    pub offset: f64,
}

#[derive(uniffi::Record)]
pub struct BridgeAlbumGridPass {
    pub laid: Arc<BridgeAlbumGridLaid>,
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
        let rows = measures.rows(self);
        let content_height = rows.content_height();
        let laid = BridgeAlbumGridLaid { rows, area: measures.area, reach: measures.reach };
        let anchored_offset = state.anchor.and_then(|anchor| anchor.offset(&laid.rows));
        let anchored = laid.stand(anchored_offset.unwrap_or(state.offset));
        let built = laid.area.built_span(anchored, laid.reach);
        let mut cells = laid.cells(built);
        let motion = before.and_then(|before| before.motion(&laid, anchored.offset, &mut cells));
        BridgeAlbumGridPass {
            resting: laid.stand(state.offset),
            content_height,
            anchored,
            built,
            cells,
            motion,
            laid: Arc::new(laid),
        }
    }
}
