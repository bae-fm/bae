//! What one display frame shows of the grid. A motion test writes it from what
//! its platform draws, and `frame_checks` judges a run of them.

use bae_bridge_motion::{BridgeFrame, BridgeRect};

/// What one display frame shows of the grid.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BridgeAlbumGridFrame {
    /// The grid's scroll, and the cards the frame draws as its items.
    pub view: BridgeFrame,
    /// The open album's detail.
    pub detail: Option<BridgeRect>,
    /// The detail that is closing.
    pub closing: Option<BridgeRect>,
    /// The words and controls of the heading above the grid.
    pub heading: Option<BridgeRect>,
}
