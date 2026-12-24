//! Where the rows have the card of a detail, from the list window's answer and
//! core's place of the card.

use std::ops::Range;

use crate::{BridgeAlbumGridChange, BridgeAlbumGridRows};

/// What core says of where a card stands in the order about to be drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BridgeAlbumGridPlaced {
    /// Core has not answered.
    Unanswered,
    /// The read failed, and the app has shown the failure.
    Unread,
    /// The order holds no such card.
    Gone,
    /// The card's list position.
    At(usize),
}

/// Where the list's latest window has a card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BridgeAlbumGridWindowMark {
    /// The window has the card's row at this position.
    At(usize),
    /// The window, which covers these positions, doesn't contain the card.
    Outside(Range<usize>),
}

/// Where the rows about to be drawn have the card of a detail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BridgeAlbumGridDetailPlace {
    At(usize),
    /// A newer answer is on its way: keep the rows drawn now.
    Wait,
    /// The grid can't say, so the rows have no detail under the card.
    Unplaced,
}

/// What the grid knows of the card of a detail.
pub struct BridgeAlbumGridDetailCard {
    /// Core's place of the card.
    pub place: BridgeAlbumGridPlaced,
    /// Where the list's latest window has the card, none when its read didn't
    /// answer for it.
    pub window: Option<BridgeAlbumGridWindowMark>,
    /// Whether the detail the grid draws now is under this card.
    pub has_drawn_detail: bool,
}

impl BridgeAlbumGridDetailPlace {
    /// The place of `card` in `rows`, which differ from the drawn ones by
    /// `change`. `list_failed` is whether a read of the list has failed, so
    /// that the grid can't count on another answer from it.
    pub fn of(
        card: BridgeAlbumGridDetailCard,
        change: BridgeAlbumGridChange,
        rows: &BridgeAlbumGridRows,
        list_failed: bool,
    ) -> Self {
        let another_order = change == BridgeAlbumGridChange::Order;
        let place = match (card.place, card.window) {
            (BridgeAlbumGridPlaced::Unread, _) => Self::Unplaced,
            // The window's own row, which the grid draws at this position.
            (_, Some(BridgeAlbumGridWindowMark::At(position))) => Self::At(position),
            // The album has left the list.
            (BridgeAlbumGridPlaced::Gone, _) => Self::Unplaced,
            (_, None) if card.has_drawn_detail || another_order => Self::Wait,
            (_, None) => Self::Unplaced,
            (BridgeAlbumGridPlaced::Unanswered, _) if another_order => Self::Wait,
            (BridgeAlbumGridPlaced::Unanswered, _) => Self::Unplaced,
            // One state of the library has the card among the window's
            // positions exactly when the window has its row, so a place among
            // them is from another state than the window.
            (
                BridgeAlbumGridPlaced::At(position),
                Some(BridgeAlbumGridWindowMark::Outside(window)),
            ) => {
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
