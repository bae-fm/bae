//! The side pane's Queue tab: the Mac's `MacPlaybackQueue`.

use std::rc::Rc;

use bae_gpui_bae_kit::{line_clock::LineNow, text};
use bae_gpui_bae_kit_services::{
    ImageCore, ImageStore, LibraryCalls, LibrarySessionHandle, PlaybackStore,
};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::GpuiContentUnavailable;
use bae_gpui_library_kit::ListedTrackActions;
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{
    div, prelude::FluentBuilder, AppContext, Context, Entity, IntoElement, ParentElement, Render,
    Styled, Window,
};

use crate::{queue_now_playing_card::GoToNowPlaying, GpuiQueueNowPlayingCard};

/// The card of the playing track, over what plays next.
pub struct GpuiPlaybackQueue<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave, I: ImageCore> {
    store: Entity<PlaybackStore>,
    actions: ListedTrackActions<H, C, E>,
    card: Entity<GpuiQueueNowPlayingCard<H, C, E, I>>,
    /// Whether nothing is to play after the playing track.
    is_empty: bool,
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave, I: ImageCore>
    GpuiPlaybackQueue<H, C, E, I>
{
    pub fn new(
        store: &Entity<PlaybackStore>,
        actions: ListedTrackActions<H, C, E>,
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
        Self { store: store.clone(), is_empty: store.read(cx).queue_is_empty(cx), actions, card }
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
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.card.clone())
            .when_some(empty, |queue, empty| queue.child(empty.element(theme, cx)))
    }
}
