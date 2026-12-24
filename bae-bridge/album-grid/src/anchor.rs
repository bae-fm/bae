//! Which slot the grid keeps on top, the scroll offset that keeps it there,
//! and how the slot is carried into another order of the list.

use tracing::warn;

use crate::{
    layout::SIDE_INSET, BridgeAlbumGridList, BridgeAlbumGridMeasures, BridgeAlbumGridPlaced,
    BridgeAlbumGridPlacedRow, BridgeAlbumGridRow, BridgeAlbumGridRows,
};

/// A slot the grid can keep on top, never a heading.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeAlbumGridSlot {
    /// The card at a list position, or the empty slot there while its row has
    /// not loaded.
    Card(u64),
    /// The open album's detail, under its album's card at a list position. The
    /// grid follows the detail to the position core gives that card.
    Detail(u64),
}

impl BridgeAlbumGridSlot {
    /// The list position of the slot's card.
    pub fn position(self) -> usize {
        match self {
            Self::Card(position) | Self::Detail(position) => position as usize,
        }
    }
}

/// The slot kept where it is on screen, `delta` points past its row's top.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct BridgeAlbumGridAnchor {
    pub slot: BridgeAlbumGridSlot,
    pub delta: f64,
}

/// How the rows about to be drawn differ from the drawn ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeAlbumGridChange {
    /// The list's order, count and groups are the drawn ones.
    Same,
    /// The count or the groups differ, in the drawn order.
    Albums,
    /// The list is in another order.
    Order,
}

/// Where the order about to be drawn has the card the anchor keeps, from core's
/// answer and the row loaded at that place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BridgeAlbumGridKeptPlace {
    /// Core has not answered.
    Unanswered,
    /// The read failed, and the app has shown the failure.
    Unread,
    /// The order holds no such card.
    Gone,
    /// Core's place is this position, whose row has not loaded.
    Unloaded(usize),
    /// The row loaded at core's place has another album.
    AnotherAlbum,
    /// The row loaded at this position, core's place, has the card.
    Loaded(usize),
}

impl BridgeAlbumGridKeptPlace {
    /// The place of a card that core has `placed`. `loaded_at_place` says
    /// whether the row the app has loaded at a position has the card, none
    /// while that row has not loaded.
    pub fn of(
        placed: BridgeAlbumGridPlaced,
        loaded_at_place: impl FnOnce(usize) -> Option<bool>,
    ) -> Self {
        match placed {
            BridgeAlbumGridPlaced::Unanswered => Self::Unanswered,
            BridgeAlbumGridPlaced::Unread => Self::Unread,
            BridgeAlbumGridPlaced::Gone => Self::Gone,
            BridgeAlbumGridPlaced::At(position) => {
                let position = position as usize;
                match loaded_at_place(position) {
                    None => Self::Unloaded(position),
                    Some(false) => Self::AnotherAlbum,
                    Some(true) => Self::Loaded(position),
                }
            }
        }
    }
}

/// The card the grid keeps on top as its rows change.
#[derive(Clone, Copy, Debug, uniffi::Record)]
pub struct BridgeAlbumGridKeptCard {
    /// The anchor on the card in the drawn rows.
    pub anchor: BridgeAlbumGridAnchor,
    /// What core says of where the card is in the order about to be drawn.
    pub placed: BridgeAlbumGridPlaced,
    /// Whether the row the app has loaded at the card's place has the card,
    /// none when that row has not loaded or core gives no place.
    pub loaded_at_place: Option<bool>,
    /// The drawn rows' scroll offset, which collapses the heading over them.
    pub offset: f64,
}

#[uniffi::export]
impl BridgeAlbumGridList {
    /// Carry the anchor on `kept`'s card into this list's rows as `measures`
    /// lay them out, which differ from the drawn ones by `change`, as
    /// `BridgeAlbumGridAnchor::carry` does. An anchor that moves keeps its
    /// height on screen, also where the new offset collapses the heading
    /// further or less than the drawn one.
    pub fn carry(
        &self,
        kept: BridgeAlbumGridKeptCard,
        change: BridgeAlbumGridChange,
        measures: BridgeAlbumGridMeasures,
    ) -> BridgeAlbumGridCarry {
        let place = BridgeAlbumGridKeptPlace::of(kept.placed, |_| kept.loaded_at_place);
        let rows = measures.rows(self);
        let carried = kept.anchor.carry(change, &rows, place);
        let BridgeAlbumGridCarry::Move(anchor) = carried else { return carried };
        // Rows with no place for the anchor's slot keep it as it is.
        let Some(offset) = anchor.offset(&rows) else { return carried };
        let delta = anchor.delta + measures.area.holding(offset, kept.offset) - offset;
        BridgeAlbumGridCarry::Move(BridgeAlbumGridAnchor { delta, ..anchor })
    }
}

/// Whether the grid can draw the rows with the anchor where it was.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Enum)]
pub enum BridgeAlbumGridCarry {
    /// Draw the rows with the anchor as it was.
    Keep,
    /// Draw the rows with this anchor. A card slot takes what the rows have at
    /// its position, and a detail slot keeps its card.
    Move(BridgeAlbumGridAnchor),
    /// Draw the rows with no anchor.
    Release,
    /// Keep the rows drawn now, and load the rows around `position` when core
    /// has placed the card there.
    Wait { position: Option<u64> },
}

impl BridgeAlbumGridAnchor {
    /// The slot on top at `offset`: the first card of the top row, or of the
    /// row below when more than half of the top row is scrolled past, or the
    /// open album's detail while any of it covers the top.
    pub fn on_top(rows: &BridgeAlbumGridRows, offset: f64) -> Option<Self> {
        let mut index = rows.visible_rows(offset..f64::INFINITY).start;
        let mut passed_half = false;
        loop {
            let row = rows.row(index)?;
            match row.kind {
                BridgeAlbumGridRow::Cards { ref positions, .. } => {
                    let more_than_half = offset - row.top > row.height / 2.;
                    if more_than_half && !passed_half && rows.row(index + 1).is_some() {
                        passed_half = true;
                    } else {
                        let slot = BridgeAlbumGridSlot::Card(positions.start as u64);
                        return Some(Self { slot, delta: offset - row.top });
                    }
                }
                BridgeAlbumGridRow::Detail { position } => {
                    let slot = BridgeAlbumGridSlot::Detail(position as u64);
                    return Some(Self { slot, delta: offset - row.top });
                }
                BridgeAlbumGridRow::Heading { .. } => {}
            }
            index += 1;
        }
    }

    /// The anchor that keeps a drawn card where it is: the card at `position`,
    /// in a row whose top is `row_top` in rows scrolled to `offset`.
    pub fn on_card(position: usize, offset: f64, row_top: f64) -> Self {
        Self { slot: BridgeAlbumGridSlot::Card(position as u64), delta: offset - row_top }
    }

    /// The offset that puts the anchor where it was on screen, or none when
    /// the rows hold no place for its slot, which is logged.
    pub fn offset(&self, rows: &BridgeAlbumGridRows) -> Option<f64> {
        let row = match self.slot {
            BridgeAlbumGridSlot::Card(position) => row_of(rows, position as usize),
            BridgeAlbumGridSlot::Detail(_) => rows.detail(),
        };
        if row.is_none() {
            warn!("the album grid's rows have no place for the slot on top, {:?}", self.slot);
        }
        Some(row?.top + self.delta)
    }

    /// This anchor for `rows` that don't have its detail: an anchor on a detail
    /// moves to that detail's card, which stays where it is on screen. None
    /// when the rows no longer hold the card, which is logged.
    pub fn off_detail(self, rows: &BridgeAlbumGridRows) -> Option<Self> {
        let BridgeAlbumGridSlot::Detail(position) = self.slot else { return Some(self) };
        let Some(row) = row_of(rows, position as usize) else {
            warn!("the album grid's rows have no card for the detail on top, {:?}", self.slot);
            return None;
        };
        Some(Self {
            slot: BridgeAlbumGridSlot::Card(position),
            delta: self.delta + row.height + SIDE_INSET,
        })
    }

    /// Carry the anchor, which is on a card or its detail, to the card's
    /// position in the rows about to be drawn, which is where core places the
    /// card. In another order the anchor takes the first slot of that place's
    /// row. An anchor whose card the order no longer holds ends. When the place
    /// read fails, the anchor stays on its list position. Until core answers,
    /// the anchor stays on its list position when the list's order, count and
    /// groups are the drawn ones, and the grid waits otherwise.
    pub fn carry(
        self,
        change: BridgeAlbumGridChange,
        rows: &BridgeAlbumGridRows,
        place: BridgeAlbumGridKeptPlace,
    ) -> BridgeAlbumGridCarry {
        let on_detail = matches!(self.slot, BridgeAlbumGridSlot::Detail(_));
        let moved = |slot| BridgeAlbumGridCarry::Move(Self { slot, delta: self.delta });
        match place {
            BridgeAlbumGridKeptPlace::Unanswered if change == BridgeAlbumGridChange::Same => {
                BridgeAlbumGridCarry::Keep
            }
            BridgeAlbumGridKeptPlace::Unanswered | BridgeAlbumGridKeptPlace::AnotherAlbum => {
                BridgeAlbumGridCarry::Wait { position: None }
            }
            // The detail leaves the rows, and the anchor moves to its card.
            BridgeAlbumGridKeptPlace::Unread if on_detail => BridgeAlbumGridCarry::Keep,
            BridgeAlbumGridKeptPlace::Unread => {
                moved(BridgeAlbumGridSlot::Card(self.slot.position() as u64))
            }
            BridgeAlbumGridKeptPlace::Gone => BridgeAlbumGridCarry::Release,
            BridgeAlbumGridKeptPlace::Unloaded(position) => {
                BridgeAlbumGridCarry::Wait { position: Some(position as u64) }
            }
            BridgeAlbumGridKeptPlace::Loaded(position) if on_detail => {
                moved(BridgeAlbumGridSlot::Detail(position as u64))
            }
            BridgeAlbumGridKeptPlace::Loaded(position) => {
                let card = if change == BridgeAlbumGridChange::Order {
                    first_of_row(rows, position)
                } else {
                    position
                };
                moved(BridgeAlbumGridSlot::Card(card as u64))
            }
        }
    }
}

/// The position of the first card of the row of the card at `position`, or
/// `position` when the rows have no card there.
pub(crate) fn first_of_row(rows: &BridgeAlbumGridRows, position: usize) -> usize {
    let first = row_of(rows, position).and_then(|row| match row.kind {
        BridgeAlbumGridRow::Cards { positions, .. } => Some(positions.start),
        BridgeAlbumGridRow::Heading { .. } | BridgeAlbumGridRow::Detail { .. } => None,
    });
    first.unwrap_or(position)
}

/// The row of cards of `rows` that has the card at `position`.
fn row_of(rows: &BridgeAlbumGridRows, position: usize) -> Option<BridgeAlbumGridPlacedRow> {
    rows.row(rows.row_for_position(position)?)
}
