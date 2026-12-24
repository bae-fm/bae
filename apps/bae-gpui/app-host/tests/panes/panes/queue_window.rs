//! A window that shows the side pane's queue over a fake library.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    line_clock::LineNow,
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgePlayOutcome, BridgePlaybackContext, BridgePlaybackSourceKind, BridgeQueueEntry,
    BridgeQueueStatus, BridgeRepeatMode,
};
use bae_gpui_bae_kit_services::{ImageStore, PlaybackStore, PreparedLibrary};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_fake_core::{
    fake_queue_entry, FakeAlbumCommands, FakeAppHandle, FakeImages, FakeLibrary, FakeOutputs,
};
use bae_gpui_library_kit::QueueActions;
use bae_gpui_playback_panes::GpuiPlaybackQueue;
use gpui::{
    div, point, px, AppContext, Bounds, Context, Entity, FocusHandle, IntoElement, Modifiers,
    MouseButton, ParentElement, Pixels, Point, Render, Styled, Window, WindowAppearance,
};

use crate::{
    component_window::ComponentWindow, test_strings::english, track_actions::TrackActionsFixture,
};

type Queue = GpuiPlaybackQueue<FakeAppHandle, FakeOutputs, FakeAlbumCommands, FakeImages>;

/// The window's root: the queue under the window's stack of menus.
pub(super) struct Pane {
    root: FocusHandle,
    stack: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    queue: Option<Entity<Queue>>,
}

impl Render for Pane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let pane = div().size_full().children(self.queue.clone());
        let content = div().size_full().relative().child(pane).child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

/// The queue window and the store that its test gives the queue's status.
pub(super) struct QueueWindow {
    pub window: ComponentWindow<Pane>,
    store: Entity<PlaybackStore>,
}

/// An entry `id` whose track is titled after it.
pub(super) fn entry(id: &str) -> BridgeQueueEntry {
    let mut entry = fake_queue_entry(id);
    entry.track.display.title = format!("Track {id}");
    entry
}

/// The entries of `ids`.
pub(super) fn entries(ids: &[&str]) -> Vec<BridgeQueueEntry> {
    ids.iter().map(|id| entry(id)).collect()
}

impl QueueWindow {
    /// The queue with `up_next` in Up next, and `upcoming` as the context's
    /// tracks; no context plays without them. Motion is off.
    pub(super) async fn open(
        up_next: Vec<BridgeQueueEntry>,
        upcoming: Option<Vec<BridgeQueueEntry>>,
    ) -> Self {
        let window = ComponentWindow::open(|window, cx| {
            focus::bind_keys(cx);
            cx.set_reduce_motion(true);
            let theme = GpuiWindowTheme::fixed(
                GpuiTheme::resolve(Default::default(), WindowAppearance::Light),
                cx,
            );
            let strings = cx.new(|_| english());
            let root = cx.focus_handle();
            let stack = cx.new(|cx| {
                Presentations::new(root.clone(), theme.clone(), strings.clone(), true, window, cx)
            });
            Pane { root, stack, theme, queue: None }
        })
        .await;
        let mut fake = FakeLibrary::new("queue");
        fake.play = Some(Ok(BridgePlayOutcome::Playing));
        fake.queue_edit = Some(Ok(()));
        fake.queue_move = Some(Ok(true));
        fake.queue_add = Some(Ok(std::num::NonZeroU32::new(1)));
        let has_context = upcoming.is_some();
        fake.upcoming = upcoming;
        let preset = fake.seed.as_ref().unwrap().saving.last_save_preset.clone();
        let handle = window.app.host.prepared(Arc::new(fake)).open(false).unwrap();
        let host = window.app.host.clone();
        let view = window.window;
        let made = Rc::new(RefCell::new(None));
        let shown = made.clone();
        window
            .app
            .cx
            .update(|cx| {
                view.update(cx, |pane, window, cx| {
                    let images = Arc::new(FakeImages::new(host.line.clone()));
                    let actions = TrackActionsFixture::new(
                        handle,
                        host,
                        preset,
                        pane.stack.clone(),
                        pane.theme.clone(),
                        window,
                        cx,
                    );
                    let queue = Rc::new(QueueActions::new(
                        actions.library.clone(),
                        actions.ui.clone(),
                        actions.strings.clone(),
                        actions.playback_store.clone(),
                        actions.drags.clone(),
                        actions.unanswered.clone(),
                    ));
                    let store = actions.playback_store.clone();
                    let images = ImageStore::new(images, cx.background_executor().clone());
                    let now: LineNow = Rc::new(|| 0);
                    let report = Rc::new(|bug: &str| panic!("{bug}"));
                    pane.queue = Some(cx.new(|cx| {
                        GpuiPlaybackQueue::new(
                            &store,
                            actions.actions.clone(),
                            queue,
                            images,
                            now,
                            report,
                            Rc::new(|_, _, _| {}),
                            cx,
                        )
                    }));
                    pane.root.focus(window, cx);
                    cx.notify();
                    *shown.borrow_mut() = Some(store);
                })
            })
            .unwrap();
        let store = made.borrow_mut().take().expect("the queue was made");
        let mut queue = Self { window, store };
        queue.status(up_next, has_context);
        queue
    }

    /// Core says Up next holds `up_next`, and whether a context plays.
    pub(super) fn status(&mut self, up_next: Vec<BridgeQueueEntry>, has_context: bool) {
        let status = BridgeQueueStatus {
            context: has_context.then_some(BridgePlaybackContext {
                kind: BridgePlaybackSourceKind::Library,
                source_title: None,
            }),
            shuffled: false,
            repeat_mode: BridgeRepeatMode::Off,
            has_next: true,
            has_previous: false,
            up_next_count: up_next.len() as u32,
            is_empty: up_next.is_empty() && !has_context,
        };
        let store = self.store.clone();
        self.window.app.cx.update(|cx| {
            store.update(cx, |store, cx| {
                store.apply_up_next(up_next, cx);
                store.apply_queue_status(status, cx);
            });
        });
        self.settle();
    }

    pub(super) fn settle(&mut self) {
        self.window.app.settle().unwrap();
    }

    /// The titles of the entries on screen, from the top.
    pub(super) fn titles(&mut self) -> Vec<String> {
        let mut texts = self.window.input.painted_texts();
        texts.retain(|(words, _)| words.starts_with("Track "));
        texts.sort_by(|a, b| a.1.origin.y.partial_cmp(&b.1.origin.y).expect("a painted place"));
        texts.into_iter().map(|(words, _)| words).collect()
    }

    /// Where the table's item `index`, an entry's row, is.
    pub(super) fn row(&mut self, index: usize) -> Bounds<Pixels> {
        let id: &'static str = format!("queue-row-{index}").leak();
        self.window.input.visual.debug_bounds(id).expect("the row is on screen")
    }

    /// Drag from the middle of item `from` to just under the top of item `to`,
    /// without letting go.
    pub(super) fn drag(&mut self, from: usize, to: usize) -> Point<Pixels> {
        let start = self.row(from).center();
        let edge = self.row(to);
        let end = point(edge.center().x, edge.top() + px(2.));
        let visual = &mut self.window.input.visual;
        visual.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
        visual.simulate_mouse_move(
            start + point(px(0.), px(8.)),
            MouseButton::Left,
            Modifiers::none(),
        );
        visual.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
        self.settle();
        end
    }

    pub(super) fn release(&mut self, at: Point<Pixels>) {
        self.window.input.visual.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        self.settle();
    }

    /// Choose the last line of the menu of item `index`, which takes its entry
    /// out of the queue.
    pub(super) fn remove_from_menu(&mut self, index: usize) {
        let at = self.row(index).center();
        let visual = &mut self.window.input.visual;
        visual.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        visual.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
        self.settle();
        self.window.input.shortcut("up");
        self.settle();
        self.window.input.shortcut("enter");
        self.settle();
    }

    pub(super) fn finish(mut self) {
        self.window.input.visual.update(|window, _| window.remove_window());
        self.window.app.finish();
    }
}
