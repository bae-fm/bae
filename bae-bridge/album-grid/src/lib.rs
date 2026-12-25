//! The apps' interface to the album grid's layout and motion: plain functions
//! of what an app measures and of what it knows of the list.
//!
//! The model names a card by its list position. The app keeps which album
//! stands at a position, and the state that exists only on screen: the slot on
//! top, the scroll offset and the running springs.
//!
//! The `test-hooks` feature adds what the apps' motion tests share: the record
//! of a display frame and the checks that judge a run of frames.

uniffi::setup_scaffolding!();

mod anchor;
mod area;
mod detail_place;
#[cfg(any(test, feature = "test-hooks"))]
mod frame;
#[cfg(any(test, feature = "test-hooks"))]
pub mod frame_checks;
mod laid;
mod layout;
mod motion;
mod pass;
mod rect;
mod spring;

#[cfg(test)]
mod anchor_tests;
#[cfg(test)]
mod cells_tests;
#[cfg(test)]
mod detail_place_tests;
#[cfg(test)]
mod frame_checks_tests;
#[cfg(test)]
mod layout_tests;
#[cfg(test)]
mod motion_tests;
#[cfg(test)]
mod pass_tests;

pub use anchor::{
    BridgeAlbumGridAnchor, BridgeAlbumGridCarry, BridgeAlbumGridChange, BridgeAlbumGridKeptCard,
    BridgeAlbumGridKeptPlace, BridgeAlbumGridSlot,
};
pub use area::{
    BridgeAlbumGridArea, BridgeAlbumGridReach, BridgeAlbumGridSpan, BridgeAlbumGridStand,
};
pub use detail_place::{
    bridge_album_grid_detail_place, bridge_album_grid_window_moved,
    bridge_album_grid_window_section, BridgeAlbumGridDetailCard, BridgeAlbumGridDetailPlace,
    BridgeAlbumGridPlaced, BridgeAlbumGridPositions, BridgeAlbumGridWindowGroup,
    BridgeAlbumGridWindowMark,
};
#[cfg(any(test, feature = "test-hooks"))]
pub use frame::{BridgeAlbumGridFrame, BridgeAlbumGridFrameCard};
pub use laid::{
    BridgeAlbumGridCell, BridgeAlbumGridLaid, BridgeAlbumGridPinned, BridgeAlbumGridPlacedCell,
    BridgeAlbumGridScrolled,
};
pub use layout::{
    bridge_album_grid_columns, bridge_album_grid_section_of, BridgeAlbumGridGroup,
    BridgeAlbumGridGroupPositions, BridgeAlbumGridList, BridgeAlbumGridListed,
    BridgeAlbumGridListedGroup, BridgeAlbumGridMetrics, BridgeAlbumGridPlacedRow,
    BridgeAlbumGridRow, BridgeAlbumGridRowHeights, BridgeAlbumGridRows, ALBUM_GRID_ROW_GAP,
};
pub use motion::{
    BridgeAlbumGridBefore, BridgeAlbumGridLeaving, BridgeAlbumGridMotion, BridgeAlbumGridPose,
};
pub use pass::{
    BridgeAlbumGridMeasures, BridgeAlbumGridOpenDetail, BridgeAlbumGridPass, BridgeAlbumGridState,
};
pub use rect::BridgeAlbumGridRect;
pub use spring::{
    bridge_album_grid_spring_shape, BridgeAlbumGridSpring, BridgeAlbumGridSpringShape,
};
