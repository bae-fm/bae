//! A found track's row, a view of its own: the Mac's `SearchTrackRow`.

use bae_gpui_bae_kit::{BridgeTrackList, BridgeTrackRow};
use bae_gpui_bae_kit_services::{ImageCore, LibraryCalls};
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    view_work_counter::ViewWorkCounter,
};
use bae_gpui_library_kit::ListedTrackState;
use bae_gpui_services::desktop_services::DesktopServices;
use gpui::{
    div, Context, ElementId, FocusHandle, IntoElement, ParentElement, Render, Role, SharedString,
    Styled, WeakEntity, Window,
};

use super::{pressing, GpuiSearchCard, SearchCardParts, SearchPick};

type FoundTrackState<H> =
    ListedTrackState<H, <H as DesktopServices>::Outputs, <H as DesktopServices>::Export, H>;

/// A plain press or Return opens the track. Ctrl or Shift with a press picks it among the
/// tracks found, and its menu and drag are a track list's.
pub(super) struct SearchTrackRow<H: DesktopServices + LibraryCalls + ImageCore> {
    card: WeakEntity<GpuiSearchCard<H>>,
    state: FoundTrackState<H>,
    focus: FocusHandle,
}

impl<H: DesktopServices + LibraryCalls + ImageCore> SearchTrackRow<H> {
    pub(super) fn new(
        card: WeakEntity<GpuiSearchCard<H>>,
        parts: &SearchCardParts<H>,
        query: String,
        row: BridgeTrackRow,
        cx: &mut Context<Self>,
    ) -> Self {
        // The search's tracks, which core reads the order of the picks from.
        let list = BridgeTrackList::Search { query };
        let (actions, images) = (parts.actions.clone(), parts.images.clone());
        let state = ListedTrackState::new(actions, images, list, row, |row| &mut row.state, cx);
        Self { card, state, focus: cx.focus_handle() }
    }

    /// Show what the search's next answer says of the track.
    pub(super) fn show(&mut self, row: &BridgeTrackRow, cx: &mut Context<Self>) {
        self.state.show(row, cx);
    }
}

impl<H: DesktopServices + LibraryCalls + ImageCore> Render for SearchTrackRow<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let track = self.state.track();
        let track_id = track.track_id.clone();
        let (album, release) = (track.display.album_id.clone(), track.display.release_id.clone());
        let id = SharedString::from(format!("search-track-{track_id}"));
        let (name, row) = self.state.draw(
            &id,
            false,
            |row, strings| {
                row.one_control = true;
                row.spoken_name(strings)
            },
            window,
            cx,
        );
        let theme = self.state.theme(cx);
        let control = Control::new(ElementId::Name(id), name, &self.focus);
        let view = control.element(div().w_full().child(row), Role::Button, theme);
        let view = self.state.attach(view, control.focus.clone(), window, cx);
        let choose = pressing(self.card.clone(), move || SearchPick::Track {
            album: album.clone(),
            release: release.clone(),
            track: track_id.clone(),
        });
        control.pressed_button(
            view,
            OnReturn::PressItself,
            move |window, cx| {
                // A press with Ctrl or Shift picks, which the row's own click did.
                let modifiers = window.modifiers();
                if !modifiers.control && !modifiers.shift {
                    choose(window, cx);
                }
            },
            cx,
        )
    }
}
