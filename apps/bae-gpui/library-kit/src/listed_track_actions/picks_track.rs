//! Picking several tracks of a list and dragging them out of it: the Mac's
//! `PicksTrack`.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
    BridgeCountLabel, BridgeTrackList,
};
use bae_gpui_bae_kit_services::{LibrarySessionHandle, TrackListReads};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_services::{
    drag_payload::TrackDragPayload, outputs::OutputCalls, track_save::TrackSave, ui_store::UiStore,
};
use gpui::{
    App, AppContext, ClickEvent, Context, Entity, IntoElement, ParentElement, Render, SharedString,
    StatefulInteractiveElement, Styled, Window,
};

use super::ListedTrackActions;

/// A drag of tracks: the row under the pointer, or every picked track, with the
/// list they are in.
pub type TrackDrag = Rc<TrackDragPayload>;

impl<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave> ListedTrackActions<H, C, E> {
    /// Wrap the caller's row of `track` in `list`, which `window` draws, so the
    /// person can pick it with other tracks of the list and drag it, or every
    /// picked track, out. Ctrl-click picks or unpicks the row, Shift-click
    /// picks the rows from the last pick to this one as core reads them from
    /// the list, and a plain click clears the picks. `drags` is false in a list
    /// whose rows move by dragging them.
    pub fn attach_picks<V: StatefulInteractiveElement>(
        &self,
        view: V,
        track: String,
        list: BridgeTrackList,
        drags: bool,
        window: &Window,
        cx: &App,
    ) -> V {
        let parts = self.parts.clone();
        let picked = parts.ui.read(cx).picked_tracks(cx).contains(&track);
        // The targets name the row's track at least, so a row that drags has a
        // payload.
        let drag = drags.then(|| parts.ui.read(cx).track_targets(&track, cx)).and_then(|tracks| {
            let count = tracks.len() as u64;
            TrackDragPayload::new(&parts.drag, tracks, list.clone())
                .map(|drag| (Rc::new(drag), count))
        });
        let window_id = window.window_handle().window_id();
        let theme = parts.save_as.theme.clone();
        let strings = parts.save_as.strings.clone();
        let view = view.aria_selected(picked).on_click(move |event: &ClickEvent, _, cx| {
            let modifiers = event.modifiers();
            if modifiers.control {
                parts.ui.update(cx, |ui, cx| {
                    ui.set_track_picked(track.clone(), !picked, cx);
                });
            } else if modifiers.shift {
                let reads = parts.library.track_list_reads();
                let list = list.clone();
                let ui = parts.ui.clone();
                let strings = parts.save_as.strings.clone();
                parts.ui.update(cx, |store, cx| {
                    store.extend_track_picks(
                        track.clone(),
                        move |anchor, target| reads.ids_between(list, anchor, target),
                        &parts.unanswered,
                        move |error, cx| {
                            bae_gpui_services::ui_store::show_error(
                                &ui, &strings, window_id, &error, None, cx,
                            )
                        },
                        cx,
                    );
                });
            } else {
                parts.ui.update(cx, |ui, cx| ui.clear_track_picks(cx));
            }
        });
        let Some((drag, count)) = drag else { return view };
        view.on_drag(drag, move |_, _, _, cx| {
            let label = BridgeCountLabel { key: "core.library.track_count".into(), count };
            let words = strings.read(cx).count_label(&label).into();
            let theme = theme.read(cx).theme();
            cx.new(|_| TrackDragPreview { words, theme })
        })
    }
}

/// What follows the pointer while tracks are dragged: how many they are.
struct TrackDragPreview {
    words: SharedString,
    theme: GpuiTheme,
}

impl Render for TrackDragPreview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .px(ThemeSpace::GROUP)
            .py(ThemeSpace::COMPACT)
            .rounded(ThemeRadius::CARD)
            .bg(self.theme.surfaces().elevated)
            .text_color(self.theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(self.words.clone())
    }
}

/// Clear the picks of the list `cx`'s view draws as the view appears and as it
/// goes, so a pick never outlives its list.
pub fn clear_picks_while_shown<T: 'static>(ui: &Entity<UiStore>, cx: &mut Context<T>) {
    ui.update(cx, |ui, cx| ui.clear_track_picks(cx));
    let ui = ui.clone();
    cx.on_release(move |_, cx| ui.update(cx, |ui, cx| ui.clear_track_picks(cx))).detach();
}
