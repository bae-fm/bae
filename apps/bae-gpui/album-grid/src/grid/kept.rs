//! The slot the grid keeps on top, with the album at it.

use bae_gpui_bae_kit::{BridgeAlbumGridAnchor, BridgeAlbumGridSlot};
use bae_gpui_bae_kit_services::AlbumCard;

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

    /// The list position of the card under the detail this slot is.
    pub(super) fn detail_card_position(&self) -> Option<usize> {
        match self.at.slot {
            BridgeAlbumGridSlot::Detail(position) => Some(position as usize),
            BridgeAlbumGridSlot::Card(_) => None,
        }
    }
}
