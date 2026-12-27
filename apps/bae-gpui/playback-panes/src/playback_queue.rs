//! The side pane's Queue tab: the Mac's `MacPlaybackQueue`.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, diagnostics::AppBug, line_clock::LineNow, text,
    theme::GpuiTheme, BridgeError,
};
use bae_gpui_bae_kit_services::{
    ImageCore, ImageStore, LibraryCalls, LibrarySessionHandle, PlaybackStore,
};
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, LibraryReadFailure, WindowAction,
};
use bae_gpui_components::GpuiContentUnavailable;
use bae_gpui_library_kit::{Dropped, ListedTrackActions, QueueActions};
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{
    div, AnyElement, App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement,
    Render, Styled, Window,
};

use crate::{GpuiQueueNowPlayingCard, GpuiQueueTable};

/// What the pane shows under the card.
#[derive(PartialEq)]
enum Below {
    /// Nothing, before core's first queue status.
    Unread,
    /// Why core could not read its queue status.
    Failed(BridgeError),
    /// The line that says nothing is to play after the playing track.
    Empty,
    /// The table of what plays next.
    Table,
}

impl Below {
    fn of(store: &PlaybackStore, cx: &App) -> Self {
        if let Some(error) = store.queue_status_read_failure().read(cx) {
            return Self::Failed(error.clone());
        }
        match store.queue_is_empty(cx) {
            None => Self::Unread,
            Some(true) => Self::Empty,
            Some(false) => Self::Table,
        }
    }
}

/// The card of the playing track, over what plays next.
///
/// Its parent embeds it uncached, because inside a cached parent a change of one
/// row renders each row on screen.
pub struct GpuiPlaybackQueue<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave, I: ImageCore> {
    store: Entity<PlaybackStore>,
    actions: ListedTrackActions<H, C, E>,
    queue: Rc<QueueActions<H>>,
    card: Entity<GpuiQueueNowPlayingCard<H, C, E, I>>,
    table: Entity<GpuiQueueTable<H, C, E, I>>,
    below: Below,
    /// The focus of the *Details* button of a failed read.
    details_focus: FocusHandle,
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
        report_bug: Rc<dyn Fn(AppBug)>,
        go_to_now_playing: WindowAction,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(actions.strings(), |_, _, cx| cx.notify()).detach();
        cx.observe(actions.theme(), |_, _, cx| cx.notify()).detach();
        let status = store.read(cx).queue_status().clone();
        cx.observe(&status, |queue, _, cx| queue.follow_status(cx)).detach();
        let failure = store.read(cx).queue_status_read_failure().clone();
        cx.observe(&failure, |queue, _, cx| queue.follow_status(cx)).detach();
        let table = cx.new(|cx| {
            GpuiQueueTable::new(
                store,
                actions.clone(),
                queue.clone(),
                images.clone(),
                report_bug.clone(),
                cx,
            )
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
        let below = Below::of(store.read(cx), cx);
        let details_focus = cx.focus_handle();
        Self { store: store.clone(), below, details_focus, actions, queue, card, table }
    }

    fn follow_status(&mut self, cx: &mut Context<Self>) {
        let below = Below::of(self.store.read(cx), cx);
        if self.below != below {
            self.below = below;
            cx.notify();
        }
    }

    /// The queue's table, for a test that reads what it laid out.
    #[cfg(feature = "test-utils")]
    pub fn table(&self) -> &Entity<GpuiQueueTable<H, C, E, I>> {
        &self.table
    }

    /// The notice of the queue status that core could not read.
    fn failed(&self, error: &BridgeError, theme: GpuiTheme, cx: &App) -> Option<AnyElement> {
        let strings = self.actions.strings();
        let error = error.display_error(strings.read(cx))?;
        let notice = LibraryReadFailure {
            id: "queue-status-failure",
            error: &error,
            retry: None,
            details_focus: self.details_focus.clone(),
        };
        Some(notice.element(self.actions.stack(), strings, theme, cx))
    }
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave, I: ImageCore> Render
    for GpuiPlaybackQueue<H, C, E, I>
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.actions.theme().read(cx).theme();
        // Uncached: a cached card would render each of its parts when one changes.
        let view = div().size_full().flex().flex_col().child(self.card.clone());
        let rest = div().flex_1().min_h_0();
        match &self.below {
            Below::Unread => view,
            Below::Failed(error) => view.child(
                rest.flex().flex_col().justify_center().children(self.failed(error, theme, cx)),
            ),
            Below::Empty => {
                let strings = self.actions.strings().read(cx);
                let empty = GpuiContentUnavailable {
                    title: text!(strings, Core, "ui.gpui.queue.empty").into(),
                    description: None,
                    actions: Vec::new(),
                };
                let queue = self.queue.clone();
                let space = Dropped::take_on(rest, move |dropped, window, cx| {
                    queue.insert_dropped(&dropped, 0, window, cx);
                });
                view.child(space.child(empty.element(theme, cx)))
            }
            Below::Table => {
                // Uncached: a cached table would render each of its rows when one row
                // changes, while an uncached table reuses the rows that did not.
                view.child(rest.w_full().child(self.table.clone()))
            }
        }
    }
}
