//! A reveal from elsewhere in the app: the grid puts the album's card on top,
//! and for a track puts its row in view and flashes it.

use bae_gpui_bae_kit::{
    BridgeAlbumGridAnchor, BridgeAlbumGridDetailPlace, BridgeAlbumGridPlaced, BridgeAlbumGridSlot,
};
use bae_gpui_bae_kit_services::{AlbumCard, ImageCore};
use bae_gpui_services::ui_store::AlbumReveal;
use gpui::Context;
use tracing::debug;

use super::{frame::place_in_rows, kept::KeptSlot, GpuiAlbumGrid};
use crate::AlbumOrder;

/// The reveal the grid has yet to finish.
pub(super) enum Reveal {
    /// The album's card has to come on top, once core has placed it.
    Album(AlbumReveal),
    /// The row of the track has to come into view, once the album's detail
    /// has drawn it.
    Track { album_id: String, track_id: String },
}

impl Reveal {
    pub(super) fn album_id(&self) -> &str {
        match self {
            Self::Album(AlbumReveal { album_id, .. }) | Self::Track { album_id, .. } => album_id,
        }
    }
}

impl<H: ImageCore> GpuiAlbumGrid<H> {
    /// Start showing what `reveal` names, in place of any reveal before it.
    pub(super) fn reveal(&mut self, reveal: &AlbumReveal, cx: &mut Context<Self>) {
        // A request that waited for the grid can name an album the person has
        // closed since.
        if self.album.as_ref() != Some(&reveal.album_id) {
            debug!(
                "dropping the reveal of album {} and track {:?}: the open album is {:?}",
                reveal.album_id, reveal.track_id, self.album
            );
            return;
        }
        self.reveal = Some(Reveal::Album(reveal.clone()));
        cx.notify();
    }

    /// Whether the reveal is of a track whose album's detail the rows drawn
    /// last have in view. The grid then keeps its scroll, as the track's row is
    /// all that has to come into view.
    pub(super) fn reveals_into_shown_detail(&self) -> bool {
        matches!(
            &self.reveal,
            Some(Reveal::Album(AlbumReveal { album_id, track_id: Some(_) }))
                if self.detail_in_view(album_id)
        )
    }

    /// Put the revealed album's card on top of the rows about to be drawn,
    /// which are in `order` and have the detail cards at `details`, once they
    /// have a place for it. With `keeps_scroll` the card stays where it is.
    pub(super) fn follow_reveal(
        &mut self,
        order: &AlbumOrder,
        details: &[(AlbumCard, BridgeAlbumGridDetailPlace)],
        keeps_scroll: bool,
        cx: &Context<Self>,
    ) {
        let Some(Reveal::Album(reveal)) = &self.reveal else { return };
        let next = reveal
            .track_id
            .clone()
            .map(|track_id| Reveal::Track { album_id: reveal.album_id.clone(), track_id });
        if keeps_scroll {
            self.reveal = next;
            return;
        }
        let card = self.open_card().expect("a reveal is of the open album");
        match place_in_rows(self.places.read(cx), order, details, &card) {
            BridgeAlbumGridPlaced::At(position) => {
                let at = BridgeAlbumGridAnchor::on_card(position as usize, 0., 0.);
                self.keep(Some(KeptSlot { at, card: Some(card) }));
                self.reveal = next;
            }
            BridgeAlbumGridPlaced::Unanswered => {}
            // The grid shows why core can't say where an album is.
            BridgeAlbumGridPlaced::Gone | BridgeAlbumGridPlaced::Unread => {
                debug!(
                    "ending the reveal of album {}: it has left the list, or core's read of its \
                     place failed",
                    card.album_id
                );
                self.reveal = None;
            }
        }
    }

    /// Whether the rows drawn last have the detail of `album_id` in view.
    fn detail_in_view(&self, album_id: &str) -> bool {
        let shown = self.shown.as_ref().is_some_and(|shown| shown.album_id() == album_id);
        let Some(frame) = self.frame.as_ref().filter(|_| shown) else { return false };
        let height = frame.settled_view_height(self.offset);
        frame
            .rows
            .detail()
            .is_some_and(|row| row.top < self.offset + height && row.top + row.height > self.offset)
    }

    /// Once the revealed track's row is drawn and nothing is moving, flash it
    /// where it shows whole, or as near the middle of the view as the content
    /// allows.
    pub(super) fn reveal_row(&mut self, cx: &mut Context<Self>) {
        let Some(Reveal::Track { album_id, track_id }) = &self.reveal else { return };
        if self.waiting || self.motion.is_some() {
            return;
        }
        let Some(frame) = &self.frame else { return };
        let shown = self.shown.as_ref().filter(|shown| shown.album_id() == album_id);
        let (Some(shown), Some(detail)) = (shown, frame.rows.detail()) else { return };
        let Some(row) = shown.track_rows().row(track_id) else { return };
        let top = detail.top + f64::from(f32::from(row.origin.y));
        let bottom = top + f64::from(f32::from(row.size.height));
        let height = frame.settled_view_height(self.offset);
        let whole = top >= self.offset && bottom <= self.offset + height;
        let middle = ((top + bottom - height) / 2.).clamp(0., frame.max_offset());
        if whole || (middle - self.offset).abs() < 0.5 {
            let track_id = track_id.clone();
            let ui = self.stores.ui.clone();
            self.reveal = None;
            cx.defer(move |cx| ui.update(cx, |ui, cx| ui.flash_track(track_id, cx)));
            return;
        }
        let slot = BridgeAlbumGridSlot::Detail(shown.position() as u64);
        let at = BridgeAlbumGridAnchor { slot, delta: middle - detail.top };
        let kept = KeptSlot { at, card: Some(shown.card().clone()) };
        self.keep(Some(kept));
        let grid = cx.entity_id();
        cx.defer(move |cx| cx.notify(grid));
    }
}
