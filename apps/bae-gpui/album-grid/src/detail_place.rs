//! Where the rows have the card of a detail, from the list window's answer and
//! core's place of the card.

use bae_gpui_bae_kit_services::WindowMark;

use crate::{AlbumGridChange, AlbumGridPlaced, AlbumGridRows};

/// Where the rows about to be drawn have the card of a detail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlbumGridDetailPlace {
    At(usize),
    /// A newer answer is on its way: keep the rows drawn now.
    Wait,
    /// The grid can't say, so the rows have no detail under the card.
    Unplaced,
}

/// What the grid knows of the card of a detail.
pub struct AlbumGridDetailCard {
    /// Core's place of the card.
    pub place: AlbumGridPlaced,
    /// Where the list's latest window has the card, none when its read didn't
    /// answer for it.
    pub window: Option<WindowMark>,
    /// Whether the detail the grid draws now is under this card.
    pub has_drawn_detail: bool,
}

impl AlbumGridDetailPlace {
    /// The place of `card` in `rows`, which differ from the drawn ones by
    /// `change`. `list_failed` is whether a read of the list has failed, so
    /// that the grid can't count on another answer from it.
    pub fn of(
        card: AlbumGridDetailCard,
        change: AlbumGridChange,
        rows: &AlbumGridRows,
        list_failed: bool,
    ) -> Self {
        let another_order = change == AlbumGridChange::Order;
        let place = match (card.place, card.window) {
            (AlbumGridPlaced::Unread, _) => Self::Unplaced,
            // The window's own row, which the grid draws at this position.
            (_, Some(WindowMark::At(position))) => Self::At(position),
            // The album has left the list.
            (AlbumGridPlaced::Gone, _) => Self::Unplaced,
            (_, None) if card.has_drawn_detail || another_order => Self::Wait,
            (_, None) => Self::Unplaced,
            (AlbumGridPlaced::Unanswered, _) if another_order => Self::Wait,
            (AlbumGridPlaced::Unanswered, _) => Self::Unplaced,
            // One state of the library has the card among the window's
            // positions exactly when the window has its row, so a place among
            // them is from another state than the window.
            (AlbumGridPlaced::At(place), Some(WindowMark::Outside(window))) => {
                let position = place.position as usize;
                if window.contains(&position) {
                    Self::Wait
                } else {
                    Self::At(position)
                }
            }
        };
        let in_rows = match place {
            // The count or the groups have yet to answer.
            Self::At(position) if rows.row_for_position(position).is_none() => Self::Wait,
            place => place,
        };
        match in_rows {
            Self::Wait if list_failed => Self::Unplaced,
            place => place,
        }
    }
}
