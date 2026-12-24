//! The side pane's Queue tab: the Mac's `MacPlaybackQueue`.

use std::rc::Rc;

use bae_gpui_album_grid::AlbumDrag;
use bae_gpui_bae_kit::{line_clock::LineNow, text};
use bae_gpui_bae_kit_services::{
    ImageCore, ImageStore, LibraryCalls, LibrarySessionHandle, PlaybackStore,
};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::GpuiContentUnavailable;
use bae_gpui_library_kit::{Dropped, ListedTrackActions, QueueActions, TrackDrag};
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{
    div, AnyView, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, StyleRefinement, Styled, Window,
};

use crate::{queue_now_playing_card::GoToNowPlaying, GpuiQueueNowPlayingCard, GpuiQueueTable};

/// The card of the playing track, over what plays next.
pub struct GpuiPlaybackQueue<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave, I: ImageCore> {
    store: Entity<PlaybackStore>,
    actions: ListedTrackActions<H, C, E>,
    queue: Rc<QueueActions<H>>,
    card: Entity<GpuiQueueNowPlayingCard<H, C, E, I>>,
    table: Entity<GpuiQueueTable<H, C, E, I>>,
    /// Whether nothing is to play after the playing track.
    is_empty: bool,
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave, I: ImageCore>
    GpuiPlaybackQueue<H, C, E, I>
{
    pub fn new(
        store: &Entity<PlaybackStore>,
        actions: ListedTrackActions<H, C, E>,
        queue: Rc<QueueActions<H>>,
        images: ImageStore<I>,
        now: LineNow,
        report_bug: Rc<dyn Fn(&str)>,
        go_to_now_playing: GoToNowPlaying,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(actions.strings(), |_, _, cx| cx.notify()).detach();
        cx.observe(actions.theme(), |_, _, cx| cx.notify()).detach();
        let status = store.read(cx).queue_status().clone();
        cx.observe(&status, |queue, _, cx| {
            let is_empty = queue.store.read(cx).queue_is_empty(cx);
            if queue.is_empty != is_empty {
                queue.is_empty = is_empty;
                cx.notify();
            }
        })
        .detach();
        let table = cx.new(|cx| {
            GpuiQueueTable::new(store, actions.clone(), queue.clone(), images.clone(), cx)
        });
        let card = cx.new(|cx| {
            GpuiQueueNowPlayingCard::new(
                store,
                actions.clone(),
                images,
                now,
                report_bug,
                go_to_now_playing,
                cx,
            )
        });
        let is_empty = store.read(cx).queue_is_empty(cx);
        Self { store: store.clone(), is_empty, actions, queue, card, table }
    }
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave, I: ImageCore> Render
    for GpuiPlaybackQueue<H, C, E, I>
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let strings = self.actions.strings().read(cx);
        let theme = self.actions.theme().read(cx).theme();
        let empty = self.is_empty.then(|| GpuiContentUnavailable {
            title: text!(strings, Core, "ui.gpui.queue.empty").into(),
            description: None,
            actions: Vec::new(),
        });
        let card = GpuiQueueNowPlayingCard::cached(&self.card, cx);
        let view = div().size_full().flex().flex_col().child(card);
        let Some(empty) = empty else {
            // Cached, so that a step of the card's strip renders no row.
            let style = StyleRefinement::default().w_full().flex_1().min_h_0();
            return view.child(AnyView::from(self.table.clone()).cached(style));
        };
        let (tracks, albums) = (self.queue.clone(), self.queue.clone());
        view.child(
            div()
                .flex_1()
                .min_h_0()
                .on_drop(move |drag: &TrackDrag, window, cx| {
                    tracks.insert_dropped(&Dropped::Tracks(drag.clone()), 0, window, cx);
                })
                .on_drop(move |drag: &AlbumDrag, window, cx| {
                    albums.insert_dropped(&Dropped::Albums(drag.clone()), 0, window, cx);
                })
                .child(empty.element(theme, cx)),
        )
    }
}
