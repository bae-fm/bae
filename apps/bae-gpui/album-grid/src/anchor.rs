//! Which slot the grid keeps on top, the scroll offset that keeps it there,
//! and how the slot is carried into another order of the list.

use bae_gpui_bae_kit::BridgeAlbumPlace;
use bae_gpui_bae_kit_services::AlbumCard;

use crate::{layout::SIDE_INSET, AlbumGridRow, AlbumGridRows};

/// A slot the grid can keep on top: a card, the empty slot of a row that has
/// not loaded or the open album's detail, never a heading.
#[derive(Clone, Debug, PartialEq)]
pub enum AlbumGridSlot {
    /// An album's card at a list position, in its artist's group when the grid
    /// groups by artist. The grid follows the album to the position core gives
    /// it.
    Card { card: AlbumCard, position: usize },
    /// The empty slot at a list position whose row has not loaded.
    Placeholder { position: usize },
    /// The open album's detail, under its album's card at a list position.
    /// The grid follows the detail to the position core gives that card.
    Detail { card: AlbumCard, position: usize },
}

/// The slot kept where it is on screen, `delta` points past its row's top.
#[derive(Clone, Debug, PartialEq)]
pub struct AlbumGridAnchor {
    pub slot: AlbumGridSlot,
    pub delta: f64,
}

/// What core says of where a card stands in the order about to be drawn.
pub enum AlbumGridPlaced {
    /// Core has not answered.
    Unanswered,
    /// The read failed, and the grid has shown the failure.
    Unread,
    /// The order holds no such card.
    Gone,
    At(BridgeAlbumPlace),
}

/// What the grid knows of the rows it is about to draw.
pub struct AlbumGridLoaded<'a> {
    /// The album at a position, none while its row has not loaded.
    pub card_at: &'a dyn Fn(usize) -> Option<AlbumCard>,
    /// Core's place for a card in this order.
    pub place_of: &'a dyn Fn(&AlbumCard) -> AlbumGridPlaced,
}

/// How the rows about to be drawn differ from the drawn ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlbumGridChange {
    /// The list's order, count and groups are the drawn ones.
    Same,
    /// The count or the groups differ, in the drawn order.
    Albums,
    /// The list is in another order.
    Order,
}

/// Whether the grid can draw the rows with the anchor where it was.
#[derive(Debug, PartialEq, Eq)]
pub enum AlbumGridCarry {
    Ready,
    /// Keep the rows drawn now, and load the rows around `position` when core
    /// has placed the card there.
    Wait {
        position: Option<usize>,
    },
}

impl AlbumGridAnchor {
    /// The slot on top at `offset`: the first card of the top row, or of the
    /// row below when more than half of the top row is scrolled past, or the
    /// open album's detail while any of it covers the top. `card_at` names the
    /// album of a loaded position, and `detail` the card the rows' detail is
    /// under, when they have one.
    pub fn on_top(
        rows: &AlbumGridRows,
        offset: f64,
        card_at: &dyn Fn(usize) -> Option<AlbumCard>,
        detail: Option<&AlbumCard>,
    ) -> Option<Self> {
        let mut index = rows.visible_rows(offset..f64::INFINITY).start;
        let mut passed_half = false;
        loop {
            let row = rows.row(index)?;
            match row.kind {
                AlbumGridRow::Cards { ref positions, .. } => {
                    let more_than_half = offset - row.top > row.height / 2.;
                    if more_than_half && !passed_half && rows.row(index + 1).is_some() {
                        passed_half = true;
                    } else {
                        return Some(Self::at(positions.start, offset - row.top, card_at));
                    }
                }
                AlbumGridRow::Detail { position } => {
                    let card = detail.expect("rows with a detail row have its card").clone();
                    let slot = AlbumGridSlot::Detail { card, position };
                    return Some(Self { slot, delta: offset - row.top });
                }
                AlbumGridRow::Heading { .. } => {}
            }
            index += 1;
        }
    }

    /// The anchor that keeps a drawn card where it is: `card`, at `position`,
    /// in a row whose top is `row_top` in rows scrolled to `offset`.
    pub fn on_card(card: AlbumCard, position: usize, offset: f64, row_top: f64) -> Self {
        Self { slot: AlbumGridSlot::Card { card, position }, delta: offset - row_top }
    }

    /// The anchor on the slot at `position`.
    pub fn at(position: usize, delta: f64, card_at: &dyn Fn(usize) -> Option<AlbumCard>) -> Self {
        let slot = match card_at(position) {
            Some(card) => AlbumGridSlot::Card { card, position },
            None => AlbumGridSlot::Placeholder { position },
        };
        Self { slot, delta }
    }

    pub fn position(&self) -> usize {
        match &self.slot {
            AlbumGridSlot::Card { position, .. }
            | AlbumGridSlot::Placeholder { position }
            | AlbumGridSlot::Detail { position, .. } => *position,
        }
    }

    pub fn card(&self) -> Option<&AlbumCard> {
        match &self.slot {
            AlbumGridSlot::Card { card, .. } | AlbumGridSlot::Detail { card, .. } => Some(card),
            AlbumGridSlot::Placeholder { .. } => None,
        }
    }

    /// The list position of the card under the detail this anchor is on.
    pub(crate) fn detail_card_position(&self) -> Option<usize> {
        match self.slot {
            AlbumGridSlot::Detail { position, .. } => Some(position),
            AlbumGridSlot::Card { .. } | AlbumGridSlot::Placeholder { .. } => None,
        }
    }

    /// Take the album of an empty slot whose row has loaded since the grid
    /// anchored on it, as after a jump to rows the list had yet to read.
    pub fn take_loaded(&mut self, card_at: &dyn Fn(usize) -> Option<AlbumCard>) {
        if let AlbumGridSlot::Placeholder { position } = self.slot {
            *self = Self::at(position, self.delta, card_at);
        }
    }

    /// The offset that puts the anchor where it was on screen, or none when
    /// the rows hold no place for its slot.
    pub fn offset(&self, rows: &AlbumGridRows) -> Option<f64> {
        let row = match self.slot {
            AlbumGridSlot::Card { position, .. } | AlbumGridSlot::Placeholder { position } => {
                rows.row(rows.row_for_position(position)?)?
            }
            AlbumGridSlot::Detail { .. } => rows.detail()?,
        };
        Some(row.top + self.delta)
    }

    /// Move an anchor on a detail that is leaving to that detail's card, which
    /// stays where it is on screen. `stays` is the album whose detail the rows
    /// are to have. Rows that no longer hold the card end the anchor.
    pub(crate) fn leave_detail(
        anchor: &mut Option<Self>,
        rows: &AlbumGridRows,
        stays: Option<&str>,
    ) {
        let Some(Self { slot: AlbumGridSlot::Detail { card, position }, delta }) = anchor.clone()
        else {
            return;
        };
        if stays == Some(card.album_id.as_str()) {
            return;
        }
        let row = rows.row_for_position(position).and_then(|row| rows.row(row));
        *anchor = row.map(|row| Self {
            slot: AlbumGridSlot::Card { card, position },
            delta: delta + row.height + SIDE_INSET,
        });
    }

    /// Move `anchor` to its card's position in the rows about to be drawn,
    /// which is where core places the card. In another order the anchor takes
    /// the first slot of that place's row. An anchor whose card the order no
    /// longer holds ends. When the place read fails, the anchor stays on its
    /// list position. Until core answers, the anchor stays on its list
    /// position when the list's order, count and groups are the drawn ones,
    /// and the grid waits otherwise.
    pub fn carry(
        anchor: &mut Option<Self>,
        change: AlbumGridChange,
        rows: &AlbumGridRows,
        loaded: &AlbumGridLoaded,
    ) -> AlbumGridCarry {
        let Some(Self { slot, delta }) = anchor.clone() else {
            return AlbumGridCarry::Ready;
        };
        let (card, position, on_detail) = match slot {
            AlbumGridSlot::Card { card, position } => (card, position, false),
            AlbumGridSlot::Detail { card, position } => (card, position, true),
            AlbumGridSlot::Placeholder { .. } => return AlbumGridCarry::Ready,
        };
        let place = match (loaded.place_of)(&card) {
            AlbumGridPlaced::Unanswered if change == AlbumGridChange::Same => {
                return AlbumGridCarry::Ready;
            }
            AlbumGridPlaced::Unanswered => return AlbumGridCarry::Wait { position: None },
            // The detail leaves the rows, and the anchor moves to its card.
            AlbumGridPlaced::Unread if on_detail => return AlbumGridCarry::Ready,
            AlbumGridPlaced::Unread => {
                *anchor = Some(Self::at(position, delta, loaded.card_at));
                return AlbumGridCarry::Ready;
            }
            AlbumGridPlaced::Gone => {
                *anchor = None;
                return AlbumGridCarry::Ready;
            }
            AlbumGridPlaced::At(place) => place,
        };
        let placed = place.position as usize;
        match (loaded.card_at)(placed) {
            None => AlbumGridCarry::Wait { position: Some(placed) },
            Some(found) if found.album_id != card.album_id => {
                AlbumGridCarry::Wait { position: None }
            }
            Some(_) if on_detail => {
                let slot = AlbumGridSlot::Detail { card, position: placed };
                *anchor = Some(Self { slot, delta });
                AlbumGridCarry::Ready
            }
            Some(found) => {
                let first = (change == AlbumGridChange::Order)
                    .then(|| rows.row(rows.row_for_position(placed)?))
                    .flatten()
                    .and_then(|row| match row.kind {
                        AlbumGridRow::Cards { positions, .. } => Some(positions.start),
                        AlbumGridRow::Heading { .. } | AlbumGridRow::Detail { .. } => None,
                    });
                *anchor = Some(match first {
                    Some(first) => Self::at(first, delta, loaded.card_at),
                    None => {
                        Self { slot: AlbumGridSlot::Card { card: found, position: placed }, delta }
                    }
                });
                AlbumGridCarry::Ready
            }
        }
    }
}
