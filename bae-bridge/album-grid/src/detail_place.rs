//! Where the rows have the card of a detail, from the list window's answer and
//! core's place of the card.

/// What core says of where a card stands in the order about to be drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeAlbumGridPlaced {
    /// Core has not answered.
    Unanswered,
    /// The read failed, and the app has shown the failure.
    Unread,
    /// The order holds no such card.
    Gone,
    /// The card's list position.
    At(u64),
}

/// What the list's latest window says of a card that its read answered for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct BridgeAlbumGridWindowMark {
    /// The list position of the window's first row.
    pub start: u64,
    /// How many rows the window has.
    pub row_count: u64,
    /// Which of those rows is the card, none when the window doesn't contain
    /// it.
    pub row: Option<u64>,
}

impl BridgeAlbumGridWindowMark {
    /// Whether `position` is among the window's positions.
    pub(crate) fn covers(&self, position: u64) -> bool {
        (self.start..self.start + self.row_count).contains(&position)
    }
}

/// What says how many list positions the rows about to be drawn have.
#[derive(Clone, Copy, Debug, uniffi::Enum)]
pub enum BridgeAlbumGridPositions {
    /// The flat grid, with as many as the list's count says.
    Flat { count: u64 },
    /// The grid by artist, whose positions end where its last artist's group
    /// does.
    ByArtist { last_first_position: u64, last_album_count: u64 },
    /// The grid by artist before its groups arrive, which has none.
    ByArtistBeforeGroups,
}

impl BridgeAlbumGridPositions {
    fn count(&self) -> u64 {
        match self {
            Self::Flat { count } => *count,
            Self::ByArtist { last_first_position, last_album_count } => {
                last_first_position + last_album_count
            }
            Self::ByArtistBeforeGroups => 0,
        }
    }
}

/// Where the rows about to be drawn have the card of a detail.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeAlbumGridDetailPlace {
    At(u64),
    /// A newer answer is on its way: keep the rows drawn now.
    Wait,
    /// The grid can't say, so the rows have no detail under the card.
    Unplaced,
}

/// What the grid knows of the card of a detail.
#[derive(uniffi::Record)]
pub struct BridgeAlbumGridDetailCard {
    /// Core's place of the card.
    pub place: BridgeAlbumGridPlaced,
    /// What the list's latest window says of the card, none when its read
    /// didn't answer for it.
    pub window: Option<BridgeAlbumGridWindowMark>,
    /// Whether the detail the grid draws now is under this card.
    pub has_drawn_detail: bool,
}

impl BridgeAlbumGridDetailPlace {
    /// The place of `card` in the rows about to be drawn, which have
    /// `position_count` list positions. `another_order` is whether they are of
    /// another order of the list than the drawn ones. `list_failed` is whether
    /// a read of the list has failed, so that the grid can't count on another
    /// answer from it.
    pub fn of(
        card: BridgeAlbumGridDetailCard,
        another_order: bool,
        position_count: u64,
        list_failed: bool,
    ) -> Self {
        let place = match (card.place, card.window) {
            (BridgeAlbumGridPlaced::Unread, _) => Self::Unplaced,
            // The window's own row, which the grid draws at this position.
            (_, Some(BridgeAlbumGridWindowMark { start, row: Some(row), .. })) => {
                Self::At(start + row)
            }
            // The album has left the list.
            (BridgeAlbumGridPlaced::Gone, _) => Self::Unplaced,
            (_, None) if card.has_drawn_detail || another_order => Self::Wait,
            (_, None) => Self::Unplaced,
            (BridgeAlbumGridPlaced::Unanswered, _) if another_order => Self::Wait,
            (BridgeAlbumGridPlaced::Unanswered, _) => Self::Unplaced,
            // One state of the library has the card among the window's
            // positions exactly when the window has its row, so a place among
            // them is from another state than the window.
            (BridgeAlbumGridPlaced::At(position), Some(window)) => {
                if window.covers(position) {
                    Self::Wait
                } else {
                    Self::At(position)
                }
            }
        };
        let in_rows = match place {
            // The count or the groups have yet to answer.
            Self::At(position) if position >= position_count => Self::Wait,
            place => place,
        };
        match in_rows {
            Self::Wait if list_failed => Self::Unplaced,
            place => place,
        }
    }
}

/// [`BridgeAlbumGridDetailPlace::of`] for an app across the bindings, which
/// knows the rows about to be drawn by their positions.
#[uniffi::export]
pub fn bridge_album_grid_detail_place(
    card: BridgeAlbumGridDetailCard,
    another_order: bool,
    positions: BridgeAlbumGridPositions,
    list_failed: bool,
) -> BridgeAlbumGridDetailPlace {
    BridgeAlbumGridDetailPlace::of(card, another_order, positions.count(), list_failed)
}
