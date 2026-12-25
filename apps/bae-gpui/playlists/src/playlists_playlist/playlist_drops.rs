//! Drops on the open playlist's page: an entry of the person's own playlist
//! moved by dragging it, and tracks and albums dropped between entries.

use std::future::Future;

use bae_gpui_album_tracks::GpuiTrackRow;
use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    BridgeBesideEntry, BridgeEntryPlace, BridgeError, BridgeInsertPlace, BridgePlaylistEntryRow,
};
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
    /// An entry moved, with the rows as the move left them, which the page shows.
    Move(Vec<BridgePlaylistEntryRow>),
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
                let place = place.then(|| page.move_place(&drag, pointer.y, cx)).flatten();
                page.mark(place.map(|(place, _)| BridgeInsertPlace::Beside { place }), cx);
            }))
            .on_drop(cx.listener(|page, drag: &EntryDrag, window, cx| {
                page.drop_entry(drag, window, cx);
            }));
        let (followed, taken) = (cx.weak_entity(), cx.weak_entity());
        let view = Dropped::follow_on(view, move |bounds, pointer, cx| {
            // A released page marks no place.
            followed.update_unless_released(cx, |page, cx| {
                let place = bounds.contains(&pointer).then(|| page.tracks_place(pointer.y, cx));
                page.mark(place.flatten(), cx);
            });
        });
        Dropped::take_on(view, move |dropped, window, cx| {
            // A released page takes no drop.
            taken.update_unless_released(cx, |page, cx| page.drop_tracks(dropped, window, cx));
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

    /// The index of the entry whose row is at `y`, and whether `y` is in the
    /// row's lower half. None over no row.
    fn row_at(&self, y: Pixels) -> Option<(usize, bool)> {
        let height = GpuiTrackRow::LISTED_HEIGHT;
        let mut item = self.list.logical_scroll_top().item_ix.max(1);
        while let Some(bounds) = self.list.bounds_for_item(item) {
            let top = bounds.top();
            if y >= top && y < top + height {
                return Some((item - 1, y >= top + height / 2.));
            }
            item += 1;
        }
        None
    }

    /// The place before or after the entry at `index`.
    fn beside(&self, index: usize, after: bool) -> BridgeBesideEntry {
        let position_id = self.entries[index].clone();
        if after {
            BridgeBesideEntry::After { position_id }
        } else {
            BridgeBesideEntry::Before { position_id }
        }
    }

    /// Where tracks dropped at `y` go: the start of an empty playlist, else
    /// beside the row there.
    fn tracks_place(&self, y: Pixels, cx: &App) -> Option<BridgeInsertPlace> {
        if !self.takes_drops() {
            return None;
        }
        if self.read_page(cx).is_some_and(|(head, _)| head.empty) {
            return Some(BridgeInsertPlace::Start);
        }
        let (index, after) = self.row_at(y)?;
        Some(BridgeInsertPlace::Beside { place: self.beside(index, after) })
    }

    /// Where the entry of `drag` goes with the pointer at `y`: beside the row
    /// that the middle of its dragged copy is over, with how many of the shown
    /// rows are above that place. None where the drop would leave the order as
    /// it is.
    fn move_place(
        &self,
        drag: &PlaylistEntryDragPayload,
        y: Pixels,
        cx: &App,
    ) -> Option<(BridgeBesideEntry, usize)> {
        let takes = self.takes_drops()
            && drag.playlist_id == self.playlist_id
            && self.parts.actions.takes_entry(drag);
        if !takes {
            return None;
        }
        let (index, after) = self.row_at(drag.middle(y, GpuiTrackRow::LISTED_HEIGHT))?;
        // Core numbers the entries from 1, so a place just before or just after
        // the dragged entry's own number is where the entry already is.
        let above = self.shown_entries(cx)[index].number - u64::from(!after);
        let number = drag.number.get();
        if above == number - 1 || above == number {
            return None;
        }
        Some((self.beside(index, after), index + usize::from(after)))
    }

    fn mark(&mut self, place: Option<BridgeInsertPlace>, cx: &mut Context<Self>) {
        if self.over != place {
            self.over = place;
            cx.notify();
        }
    }

    fn drop_entry(&mut self, drag: &EntryDrag, window: &mut Window, cx: &mut Context<Self>) {
        self.mark(None, cx);
        let y = window.mouse_position().y;
        let Some((place, above)) = self.move_place(drag, y, cx) else { return };
        let rows = moved(self.shown_entries(cx), &drag.position_id, above);
        let write = self.parts.library.playlist_writes().move_entry(
            self.playlist_id.clone(),
            drag.position_id.clone(),
            BridgeEntryPlace::Beside { place },
        );
        self.send(PendingDrop::Move(rows), write, window, cx);
    }

    fn drop_tracks(&mut self, dropped: Dropped, window: &mut Window, cx: &mut Context<Self>) {
        self.mark(None, cx);
        let Some(place) = self.tracks_place(window.mouse_position().y, cx) else { return };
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
        self.parts.commands.write(write, window, cx, move |_, cx| {
            // A released page shows no drop.
            page.update_unless_released(cx, |page, cx| {
                page.pending = None;
                page.follow_page(cx);
                cx.notify();
            });
        });
        self.follow_page(cx);
        cx.notify();
    }
}

/// `rows` with the entry `position_id` moved below the first `above` of them.
fn moved(
    rows: &[BridgePlaylistEntryRow],
    position_id: &str,
    above: usize,
) -> Vec<BridgePlaylistEntryRow> {
    let (before, after) = rows.split_at(above);
    let stays = |row: &&BridgePlaylistEntryRow| row.position_id != position_id;
    let entry = rows.iter().filter(|row| row.position_id == position_id);
    before.iter().filter(stays).chain(entry).chain(after.iter().filter(stays)).cloned().collect()
}
