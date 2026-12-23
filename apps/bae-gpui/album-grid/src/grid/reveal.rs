//! A reveal from elsewhere in the app: the grid puts the album's card on top,
//! and for a track puts its row in view and flashes it.

use bae_gpui_bae_kit_services::ImageCore;
use bae_gpui_services::ui_store::AlbumReveal;
use gpui::Context;

use super::GpuiAlbumGrid;
use crate::{AlbumGridAnchor, AlbumGridSlot, AlbumOrder};

/// The reveal the grid has yet to finish.
pub(super) enum Reveal {
    /// The album's card has to come on top, once core has placed it.
    Album { album_id: String, track_id: Option<String> },
    /// The row of the track has to come into view, once the album's detail
    /// has drawn it.
    Track { album_id: String, track_id: String },
}

impl Reveal {
    pub(super) fn album_id(&self) -> &str {
        match self {
            Self::Album { album_id, .. } | Self::Track { album_id, .. } => album_id,
        }
    }
}

impl<H: ImageCore> GpuiAlbumGrid<H> {
    /// Start showing what `reveal` names, in place of any reveal before it.
    pub(super) fn reveal(&mut self, reveal: &AlbumReveal, cx: &mut Context<Self>) {
        let album_id = reveal.album_id.clone();
        // A request that waited for the grid can name an album the person has
        // closed since.
        if self.album.as_ref() != Some(&album_id) {
            return;
        }
        self.reveal = Some(Reveal::Album { album_id, track_id: reveal.track_id.clone() });
        cx.notify();
    }

    /// Put the revealed album's card on top, once core has placed it in
    /// `order`. An open detail in view keeps its place for a track, whose row
    /// is all that has to come into view.
    pub(super) fn follow_reveal(&mut self, order: &AlbumOrder, cx: &Context<Self>) {
        let Some(Reveal::Album { album_id, track_id }) = &self.reveal else { return };
        let (album_id, track_id) = (album_id.clone(), track_id.clone());
        let next = track_id.map(|track_id| Reveal::Track { album_id: album_id.clone(), track_id });
        if next.is_some() && self.detail_in_view(&album_id) {
            self.reveal = next;
            return;
        }
        let card = self.open_card().expect("a reveal is of the open album");
        let request = Self::place_request(order, card.clone());
        let Some(answer) = self.places.read(cx).answer(&request) else { return };
        match answer {
            Ok(Some(place)) => {
                let position = place.position as usize;
                self.anchor = Some(AlbumGridAnchor::on_card(card, position, 0., 0.));
                self.reveal = next;
            }
            // The album has left the list, or the grid has shown why core
            // can't say where it is.
            Ok(None) | Err(_) => self.reveal = None,
        }
    }

    /// Whether the rows drawn last have the detail of `album_id` in view.
    fn detail_in_view(&self, album_id: &str) -> bool {
        let shown = self.shown.as_ref().is_some_and(|shown| shown.album_id() == album_id);
        let Some(frame) = self.frame.as_ref().filter(|_| shown) else { return false };
        frame.rows.detail().is_some_and(|row| {
            row.top < self.offset + frame.height && row.top + row.height > self.offset
        })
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
        let whole = top >= self.offset && bottom <= self.offset + frame.height;
        let middle = ((top + bottom - frame.height) / 2.).clamp(0., frame.max_offset());
        if whole || (middle - self.offset).abs() < 0.5 {
            let track_id = track_id.clone();
            let ui = self.stores.ui.clone();
            self.reveal = None;
            cx.defer(move |cx| ui.update(cx, |ui, cx| ui.flash_track(track_id, cx)));
            return;
        }
        let slot = AlbumGridSlot::Detail { card: shown.card().clone(), position: shown.position() };
        self.anchor = Some(AlbumGridAnchor { slot, delta: middle - detail.top });
        let grid = cx.entity_id();
        cx.defer(move |cx| cx.notify(grid));
    }
}
