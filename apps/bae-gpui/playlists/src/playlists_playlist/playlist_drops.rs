//! Drops on the open playlist's page: an entry of the person's own playlist
//! moved by dragging it, and tracks and albums dropped between entries.

use std::future::Future;

use bae_gpui_album_tracks::GpuiTrackRow;
use bae_gpui_bae_kit::{BridgeBesideEntry, BridgeEntryPlace, BridgeError, BridgeInsertPlace};
use bae_gpui_bae_kit_services::{ImageCore, LibraryCalls, LibrarySessionHandle, PlaylistWrites};
use bae_gpui_library_kit::Dropped;
use bae_gpui_services::{
    drag_payload::PlaylistEntryDragPayload, outputs::OutputCalls, track_save::TrackSave,
};
use gpui::{App, Context, DragMoveEvent, InteractiveElement, Pixels, Window};

use super::GpuiPlaylistsPlaylist;
use crate::playlist_entry_view::EntryDrag;

/// A drop whose write has not returned. The page takes no other edit until it does.
pub(super) enum PendingDrop {
    /// Tracks added at a place, which the line keeps marking.
    Add(BridgeInsertPlace),
    /// An entry moved, with the position ids in the order the page shows.
    Move(Vec<String>),
}

impl<H, C, E, I> GpuiPlaylistsPlaylist<H, C, E, I>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
{
    /// Take the drags over `view`, which fills the page.
    pub(super) fn take_drops<V: InteractiveElement>(view: V, cx: &mut Context<Self>) -> V {
        let view = view
            .on_drag_move(cx.listener(|page, event: &DragMoveEvent<EntryDrag>, _, cx| {
                let drag = event.drag(cx).clone();
                let pointer = event.event.position;
                let place = event.bounds.contains(&pointer);
                let place = place.then(|| page.move_place(&drag, pointer.y)).flatten();
                page.mark(place.map(|place| BridgeInsertPlace::Beside { place }), cx);
            }))
            .on_drop(cx.listener(|page, drag: &EntryDrag, window, cx| {
                page.drop_entry(drag, window, cx);
            }));
        let (followed, taken) = (cx.weak_entity(), cx.weak_entity());
        let view = Dropped::follow_on(view, move |bounds, pointer, cx| {
            // A released page marks no place.
            drop(followed.update(cx, |page, cx| {
                let place = bounds.contains(&pointer).then(|| page.tracks_place(pointer.y));
                page.mark(place.flatten(), cx);
            }));
        });
        Dropped::take_on(view, move |dropped, window, cx| {
            // A released page takes no drop.
            drop(taken.update(cx, |page, cx| page.drop_tracks(dropped, window, cx)));
        })
    }

    /// The place the page's line marks: the one a running add goes to, else the
    /// one the drag under way would drop into.
    pub(super) fn line(&self, cx: &App) -> Option<BridgeInsertPlace> {
        match &self.pending {
            Some(PendingDrop::Add(place)) => Some(place.clone()),
            _ => self.over.clone().filter(|_| cx.has_active_drag()),
        }
    }

    fn takes_drops(&self) -> bool {
        self.yours && self.pending.is_none()
    }

    /// The place beside the row at `y`: after it in its lower half, else before
    /// it. None over no row.
    fn row_at(&self, y: Pixels) -> Option<BridgeBesideEntry> {
        let height = GpuiTrackRow::LISTED_HEIGHT;
        let mut item = self.list.logical_scroll_top().item_ix.max(1);
        while let Some(bounds) = self.list.bounds_for_item(item) {
            let top = bounds.top();
            if y >= top && y < top + height {
                let position_id = self.entries[item - 1].clone();
                return Some(if y < top + height / 2. {
                    BridgeBesideEntry::Before { position_id }
                } else {
                    BridgeBesideEntry::After { position_id }
                });
            }
            item += 1;
        }
        None
    }

    /// Where tracks dropped at `y` go: the start of an empty playlist, else
    /// beside the row there.
    fn tracks_place(&self, y: Pixels) -> Option<BridgeInsertPlace> {
        if !self.takes_drops() {
            return None;
        }
        if self.entries.is_empty() {
            return Some(BridgeInsertPlace::Start);
        }
        Some(BridgeInsertPlace::Beside { place: self.row_at(y)? })
    }

    /// Where the entry of `drag` goes with the pointer at `y`: beside the row
    /// that the middle of its dragged copy is over, unless that leaves the order
    /// as it is.
    fn move_place(&self, drag: &PlaylistEntryDragPayload, y: Pixels) -> Option<BridgeBesideEntry> {
        let takes = self.takes_drops()
            && drag.playlist_id == self.playlist_id
            && self.parts.actions.takes_entry(drag);
        if !takes {
            return None;
        }
        let place = self.row_at(drag.middle(y, GpuiTrackRow::LISTED_HEIGHT))?;
        (moved(&self.entries, &drag.position_id, &place) != self.entries).then_some(place)
    }

    fn mark(&mut self, place: Option<BridgeInsertPlace>, cx: &mut Context<Self>) {
        if self.over != place {
            self.over = place;
            cx.notify();
        }
    }

    fn drop_entry(&mut self, drag: &EntryDrag, window: &mut Window, cx: &mut Context<Self>) {
        self.mark(None, cx);
        let Some(place) = self.move_place(drag, window.mouse_position().y) else { return };
        let order = moved(&self.entries, &drag.position_id, &place);
        let write = self.parts.library.playlist_writes().move_entry(
            self.playlist_id.clone(),
            drag.position_id.clone(),
            BridgeEntryPlace::Beside { place },
        );
        self.send(PendingDrop::Move(order), write, window, cx);
    }

    fn drop_tracks(&mut self, dropped: Dropped, window: &mut Window, cx: &mut Context<Self>) {
        self.mark(None, cx);
        let Some(place) = self.tracks_place(window.mouse_position().y) else { return };
        let read = self.parts.actions.dropped_tracks(&dropped);
        let writes = self.parts.library.playlist_writes();
        let (playlist, at) = (self.playlist_id.clone(), place.clone());
        let write = async move { writes.insert_tracks(playlist, read.await?, at).await };
        self.send(PendingDrop::Add(place), write, window, cx);
    }

    /// Run a drop's write, showing `pending` until it returns.
    fn send(
        &mut self,
        pending: PendingDrop,
        write: impl Future<Output = Result<(), BridgeError>> + 'static,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.pending = Some(pending);
        let page = cx.weak_entity();
        self.parts.commands.write(write, window, cx, move |cx| {
            // A released page shows no drop.
            drop(page.update(cx, |page, cx| {
                page.pending = None;
                page.follow_page(cx);
                cx.notify();
            }));
        });
        self.follow_page(cx);
        cx.notify();
    }
}

/// `order` with `entry` moved to `place`, or `order` itself when `place` is
/// beside `entry`.
fn moved(order: &[String], entry: &str, place: &BridgeBesideEntry) -> Vec<String> {
    let (beside, after) = match place {
        BridgeBesideEntry::Before { position_id } => (position_id, 0),
        BridgeBesideEntry::After { position_id } => (position_id, 1),
    };
    let mut moved: Vec<String> = order.iter().filter(|id| *id != entry).cloned().collect();
    let Some(at) = moved.iter().position(|id| id == beside) else { return order.to_vec() };
    moved.insert(at + after, entry.into());
    moved
}
