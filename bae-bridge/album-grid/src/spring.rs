//! Which spring a change of layout moves the grid on.

use crate::{BridgeAlbumGridChange, BridgeAlbumGridRows};

/// The springs the grid moves on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeAlbumGridSpring {
    /// A change of the grid's own, such as other columns.
    Grid,
    /// The side pane opening or closing, which the pane moves on too.
    Pane,
}

impl BridgeAlbumGridSpring {
    /// The spring's response in seconds and its damping ratio, as SwiftUI's
    /// spring takes them.
    pub fn response_and_damping_ratio(self) -> (f32, f32) {
        match self {
            Self::Grid => (0.30, 0.85),
            Self::Pane => (0.24, 0.88),
        }
    }

    /// The spring the grid moves on from the rows `before` to the rows `after`,
    /// none when the change shows at once. A change of the grid's columns or of
    /// the side pane beside it moves it on a spring, and so does a detail that
    /// opens, closes, switches or takes another height.
    pub fn for_change(
        before: &BridgeAlbumGridRows,
        after: &BridgeAlbumGridRows,
        change: BridgeAlbumGridChange,
        side_pane_moved: bool,
        detail_switched: bool,
    ) -> Option<Self> {
        let (old, new) = (before.metrics(), after.metrics());
        let relaid = old != new;
        let columns_or_pane = if change == BridgeAlbumGridChange::Order || !relaid {
            None
        } else if side_pane_moved {
            Some(Self::Pane)
        } else {
            (old.columns != new.columns).then_some(Self::Grid)
        };
        let height = |rows: &BridgeAlbumGridRows| rows.detail().map(|row| row.height);
        let grew =
            change == BridgeAlbumGridChange::Same && !relaid && height(before) != height(after);
        columns_or_pane.or((detail_switched || grew).then_some(Self::Grid))
    }
}

/// A spring's response in seconds and its damping ratio, as SwiftUI's spring
/// takes them.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct BridgeAlbumGridSpringShape {
    pub response: f32,
    pub damping_ratio: f32,
}

/// The shape of `spring`, for an app across the bridge.
#[uniffi::export]
pub fn bridge_album_grid_spring_shape(spring: BridgeAlbumGridSpring) -> BridgeAlbumGridSpringShape {
    let (response, damping_ratio) = spring.response_and_damping_ratio();
    BridgeAlbumGridSpringShape { response, damping_ratio }
}
