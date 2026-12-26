//! Which spring a change of layout moves the grid on.

use bae_bridge_motion::BridgeSpring;

use crate::{BridgeAlbumGridChange, BridgeAlbumGridRows};

/// The spring the grid moves on from the rows `before` to the rows `after`,
/// none when the change shows at once. A change of the grid's columns or of
/// the side pane beside it moves it on a spring, and so does a detail that
/// opens, closes, switches or takes another height.
pub fn spring_for_change(
    before: &BridgeAlbumGridRows,
    after: &BridgeAlbumGridRows,
    change: BridgeAlbumGridChange,
    side_pane_moved: bool,
    detail_switched: bool,
) -> Option<BridgeSpring> {
    let (old, new) = (before.metrics(), after.metrics());
    let relaid = old != new;
    let columns_or_pane = if change == BridgeAlbumGridChange::Order || !relaid {
        None
    } else if side_pane_moved {
        Some(BridgeSpring::Pane)
    } else {
        (old.columns != new.columns).then_some(BridgeSpring::Rows)
    };
    let height = |rows: &BridgeAlbumGridRows| rows.detail().map(|row| row.height);
    let grew = change == BridgeAlbumGridChange::Same && !relaid && height(before) != height(after);
    columns_or_pane.or((detail_switched || grew).then_some(BridgeSpring::Rows))
}
