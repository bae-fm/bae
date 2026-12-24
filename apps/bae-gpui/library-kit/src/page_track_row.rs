//! A track in a page's list, where no click plays: a work's recording. The Mac's
//! `PageTrackRow`.

use bae_gpui_bae_kit::{BridgeTrackList, BridgeTrackRow};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore, LibraryCalls, LibrarySessionHandle};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{
    div, ClickEvent, Context, FocusHandle, InteractiveElement, IntoElement, ParentElement, Render,
    Role, SharedString, StatefulInteractiveElement, Styled, Window,
};

use crate::{ListedTrackActions, ListedTrackState};

/// A [`GpuiTrackRow`](bae_gpui_album_tracks::GpuiTrackRow) of a page's list, which
/// fills under the pointer. A double click opens the track's album at the track,
/// and the person picks tracks together, drags them out and opens the track menu
/// on it.
pub struct PageTrackRow<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave, I: ImageCore> {
    state: ListedTrackState<H, C, E, I>,
    focus: FocusHandle,
}

impl<H, C, E, I> PageTrackRow<H, C, E, I>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
{
    pub fn new(
        actions: ListedTrackActions<H, C, E>,
        images: ImageStore<I>,
        list: BridgeTrackList,
        row: BridgeTrackRow,
        cx: &mut Context<Self>,
    ) -> Self {
        let state = ListedTrackState::new(actions, images, list, row, |row| &mut row.state, cx);
        Self { state, focus: cx.focus_handle() }
    }

    pub fn track_id(&self) -> &str {
        &self.state.track().track_id
    }

    /// Show what the list's next answer says of the row's track.
    pub fn show(&mut self, row: &BridgeTrackRow, cx: &mut Context<Self>) {
        self.state.show(row, cx);
    }

    fn click(&mut self, event: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        if event.click_count() == 2 {
            self.state.go_to_album(cx);
        }
    }
}

impl<H, C, E, I> Render for PageTrackRow<H, C, E, I>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let id = SharedString::from(format!("page-track-{}", self.track_id()));
        let ((), row) = self.state.draw(&id, true, |_, _| (), window, cx);
        let debug = id.clone();
        // A screen reader's focus and the row's picked state are the item's.
        let view = div()
            .id(id)
            .debug_selector(move || debug.into())
            .role(Role::ListItem)
            .aria_label(self.state.track().display.title.clone())
            .w_full()
            .on_click(cx.listener(Self::click));
        self.state.attach(view, self.focus.clone(), window, cx).child(row)
    }
}
