//! The slot the grid keeps on top, with the album at it, and the one a change of
//! the columns' width stopped short of.

use bae_gpui_bae_kit::{
    BridgeAlbumGridAnchor, BridgeAlbumGridPlaced, BridgeAlbumGridRows, BridgeAlbumGridSlot,
};
use bae_gpui_bae_kit_services::{AlbumCard, ImageCore};
use gpui::App;
use tracing::{debug, warn};

use super::{
    detail::ShownDetail,
    frame::{loaded_card, placed},
    GpuiAlbumGrid,
};
use crate::AlbumOrder;

/// The grid's anchor and the album it is on, which the anchor doesn't name.
pub(super) struct KeptSlot {
    pub at: BridgeAlbumGridAnchor,
    /// The album of the card or of the detail, none for a slot whose row had
    /// not loaded.
    pub card: Option<AlbumCard>,
}

impl KeptSlot {
    /// `at` with the album at it: a card slot has the one `card_at` names at
    /// its position, and a detail slot has `detail`, the card its detail is
    /// under.
    pub(super) fn reading(
        at: BridgeAlbumGridAnchor,
        card_at: &dyn Fn(usize) -> Option<AlbumCard>,
        detail: Option<&AlbumCard>,
    ) -> Self {
        let card = match at.slot {
            BridgeAlbumGridSlot::Card(position) => card_at(position as usize),
            BridgeAlbumGridSlot::Detail(_) => {
                Some(detail.expect("a detail on top has its card").clone())
            }
        };
        Self { at, card }
    }
}

impl<H: ImageCore> GpuiAlbumGrid<H> {
    /// Keep `anchor` on top from now on, none for nil: the person chose it,
    /// which ends the way back to what a change of the width stopped short of.
    pub(super) fn keep(&mut self, anchor: Option<KeptSlot>) {
        self.anchor = anchor;
        self.stopped_short_of = None;
    }

    /// As a change of the columns' width begins, the anchor is the one that the
    /// last change stopped short of, while `rows` have a place for it. Its card
    /// is where core places it in `order`, and where it was while core has not
    /// answered or its read failed.
    pub(super) fn width_changes(
        &mut self,
        order: &AlbumOrder,
        rows: &BridgeAlbumGridRows,
        cx: &App,
    ) {
        let Some(KeptSlot { at, card }) = self.stopped_short_of.take() else { return };
        let placed = card.as_ref().map(|card| placed(self.places.read(cx), order, card));
        let slot = match placed {
            Some(BridgeAlbumGridPlaced::At(position)) => match at.slot {
                BridgeAlbumGridSlot::Card(_) => BridgeAlbumGridSlot::Card(position),
                BridgeAlbumGridSlot::Detail(_) => BridgeAlbumGridSlot::Detail(position),
            },
            Some(BridgeAlbumGridPlaced::Gone) => {
                debug!(
                    "core places no card for what the columns stopped short of, {card:?}; the \
                     grid does not go back to it"
                );
                return;
            }
            Some(BridgeAlbumGridPlaced::Unanswered | BridgeAlbumGridPlaced::Unread) | None => {
                at.slot
            }
        };
        if rows.row_for_position(slot.position()).is_none() {
            warn!(
                "the rows have no place for what the columns stopped short of, {slot:?}; the grid \
                 does not go back to it"
            );
            return;
        }
        self.anchor = Some(KeptSlot { at: BridgeAlbumGridAnchor { slot, ..at }, card });
    }

    /// Where the content's ends stop the scroll short of the anchor, the slot
    /// then on top is the anchor, none at the grid's top, so that a later change
    /// keeps what the screen shows. A change of the columns' width
    /// (`width_changed`) also keeps the anchor it did not reach, for the next.
    pub(super) fn anchor_at_stop(&mut self, width_changed: bool, cx: &App) {
        if self.waiting {
            return;
        }
        let (Some(frame), Some(kept)) = (&self.frame, &self.anchor) else { return };
        // A reveal scrolls to the open album's card before its detail gives the
        // content the room that brings the card to the top.
        let detailed = frame.rows.detail().and(self.shown.as_ref()).map(ShownDetail::album_id);
        let detail_to_come = matches!(kept.at.slot, BridgeAlbumGridSlot::Card(_))
            && kept.card.as_ref().is_some_and(|card| {
                let album = Some(card.album_id.as_str());
                album == self.album.as_deref() && album != detailed
            });
        if detail_to_come {
            return;
        }
        let Some(place) = kept.at.offset(&frame.rows) else { return };
        if (place - self.offset).abs() < 0.5 {
            return;
        }
        // The cards of these rows are not drawn yet, so the list names them.
        let list = self.stores.list.read(cx);
        let top = self.slot_on_top(&|position| loaded_card(list, position).map(|(card, _)| card));
        let short = std::mem::replace(&mut self.anchor, top);
        if width_changed {
            self.stopped_short_of = short;
        }
    }
}
