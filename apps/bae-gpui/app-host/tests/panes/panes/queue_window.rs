//! A window that shows the side pane's queue over a fake library.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    sync::Arc,
    time::Duration,
};

use bae_gpui_album_tracks::GpuiTrackRow;
use bae_gpui_app_host::pictures::{answer_numbered_cover, decode_covers, numbered_cover};
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    diagnostics::{AppBug, BugReports},
    line_clock::LineNow,
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeCoverImageSource, BridgeError, BridgeErrorCategory, BridgeFrame, BridgeFrameItem,
    BridgeNowPlayingDisplay, BridgePlayOutcome, BridgePlaybackContext, BridgePlaybackPauseReason,
    BridgePlaybackSourceKind, BridgePlaybackValueState, BridgeQueueEntry, BridgeQueueStatus,
    BridgeQueueTable, BridgeRect, BridgeRepeatMode, BridgeTrackList, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{ImageStore, PlaybackStore, PreparedLibrary};
use bae_gpui_bae_kit_views::{
    focus,
    shot_elements::Role,
    view_work_counter::{ViewWorkCounter, WindowWork},
    Presentations,
};
use bae_gpui_fake_core::{
    fake_current_track, fake_queue_entry, FakeAlbumCommands, FakeAppHandle, FakeImages,
    FakeLibrary, FakeOutputs, FakeUpcoming, FakeUpcomingAnswer,
};
use bae_gpui_library_kit::{QueueActions, TrackDrag};
use bae_gpui_playback_panes::{GpuiPlaybackQueue, GpuiQueueTable};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert, drag_payload::TrackDragPayload, ui_store::UiStore,
};
use bae_gpui_test_support::next_frame;
use bae_gpui_work_budgets::{answered_input, WorkBudget};
use gpui::{
    div, point, px, size, AppContext, Background, Bounds, Context, Entity, FocusHandle,
    InteractiveElement, IntoElement, Modifiers, MouseButton, ParentElement, Pixels, Point, Render,
    StatefulInteractiveElement, Styled, Window, WindowAppearance, WindowId,
};

use crate::{
    component_window::ComponentWindow, test_strings::english, track_actions::TrackActionsFixture,
};

/// The tracks that are dragged in from elsewhere.
const ELSEWHERE: [&str; 2] = ["x", "y"];
/// How many entries [`covered`] has a cover for.
const COVERS: u32 = 24;
/// The time from one display frame to the next.
pub(super) const FRAME: Duration = Duration::from_nanos(16_666_667);

/// The entry `number`, with the cover of its number.
pub(super) fn covered(number: u32) -> BridgeQueueEntry {
    assert!((1..=COVERS).contains(&number), "no cover {number}");
    let mut entry = entry(&number.to_string());
    entry.track.display.cover_image = Some(numbered_cover(number));
    entry
}

/// The entries of `numbers`, each [`covered`].
pub(super) fn all_covered(numbers: impl IntoIterator<Item = u32>) -> Vec<BridgeQueueEntry> {
    numbers.into_iter().map(covered).collect()
}

type Queue = GpuiPlaybackQueue<FakeAppHandle, FakeOutputs, FakeAlbumCommands, FakeImages>;
type Table = GpuiQueueTable<FakeAppHandle, FakeOutputs, FakeAlbumCommands, FakeImages>;

/// The window's root: the queue under the window's stack of menus, and two
/// tracks to drag into the queue from elsewhere.
pub(super) struct Pane {
    root: FocusHandle,
    stack: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    opened: Option<Opened>,
}

/// What the window shows once the library is open.
struct Opened {
    queue: Entity<Queue>,
    tracks: TrackDrag,
}

impl Render for Pane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let pane = div().size_full().children(self.opened.as_ref().map(|open| open.queue.clone()));
        let tracks = self.opened.as_ref().map(|open| {
            div()
                .id("tracks-elsewhere")
                .debug_selector(|| "tracks-elsewhere".into())
                .absolute()
                .bottom_0()
                .right_0()
                .size(px(30.))
                .on_drag(open.tracks.clone(), |_, _, _, cx| cx.new(|_| gpui::Empty))
        });
        let content =
            div().size_full().relative().child(pane).children(tracks).child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

/// The queue window and the store that its test gives the queue's status.
pub(super) struct QueueWindow {
    pub window: ComponentWindow<Pane>,
    pub store: Entity<PlaybackStore>,
    /// The store that has the person's picks.
    pub ui: Entity<UiStore>,
    /// How many times the card asked to go to the playing track.
    pub went: Rc<Cell<usize>>,
    /// The alert that shows a failed call's error.
    pub alert: Entity<AppErrorAlert>,
    /// What a test gives the context's upcoming entries through.
    pub upcoming: FakeUpcoming,
    images: ImageStore<FakeImages>,
    /// Where the queue's bugs go once a test records them; one fails the test
    /// until then.
    bugs: Rc<RefCell<Option<BugReports>>>,
}

/// The playing state of a track titled `title`.
pub(super) fn playing(title: &str) -> BridgePlaybackValueState {
    let mut track = fake_current_track("playing");
    if let BridgeNowPlayingDisplay::Library { track } = &mut track.display {
        track.display.title = title.into();
    }
    BridgePlaybackValueState::Playing { track }
}

/// The paused state of a track titled `title`.
pub(super) fn paused(title: &str) -> BridgePlaybackValueState {
    let BridgePlaybackValueState::Playing { track } = playing(title) else {
        unreachable!("a playing state")
    };
    BridgePlaybackValueState::Paused { track, reason: BridgePlaybackPauseReason::Manual }
}

/// Core's queue status, and Up next's entries, into `store`.
pub(super) fn answer(
    store: &mut PlaybackStore,
    up_next: Vec<BridgeQueueEntry>,
    has_context: bool,
    shuffled: bool,
    cx: &mut Context<PlaybackStore>,
) {
    let count = up_next.len() as u32;
    store.apply_up_next(up_next, cx);
    store.apply_queue_status(status(count, has_context, shuffled), cx);
}

/// The queue status that counts `up_next_count` entries in Up next.
fn status(up_next_count: u32, has_context: bool, shuffled: bool) -> BridgeQueueStatus {
    BridgeQueueStatus {
        context: has_context.then_some(BridgePlaybackContext {
            kind: BridgePlaybackSourceKind::Library,
            source_title: None,
        }),
        shuffled,
        repeat_mode: BridgeRepeatMode::Off,
        has_next: true,
        has_previous: false,
        up_next_count,
        is_empty: up_next_count == 0 && !has_context,
    }
}

/// An entry `id` whose track is titled after it.
pub(super) fn entry(id: &str) -> BridgeQueueEntry {
    let mut entry = fake_queue_entry(id);
    entry.track.display.title = format!("Track {id}");
    entry
}

/// How often each instance that rendered in `work` did, of the views whose
/// type's name ends in `view`.
pub(super) fn renders(work: &HashMap<WindowId, WindowWork>, view: &str) -> Vec<usize> {
    work.values()
        .flat_map(|window| &window.renders)
        .filter(|(name, _)| name.ends_with(view))
        .flat_map(|(_, instances)| instances.values().copied())
        .collect()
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
        Self::open_with(up_next, upcoming, |_| {}).await
    }

    /// [`Self::open`] over the fake library as `change` leaves it.
    pub(super) async fn open_with(
        up_next: Vec<BridgeQueueEntry>,
        upcoming: Option<Vec<BridgeQueueEntry>>,
        change: impl FnOnce(&mut FakeLibrary),
    ) -> Self {
        let has_context = upcoming.is_some();
        let mut queue = Self::unread(upcoming, change).await;
        queue.status(up_next, has_context);
        queue
    }

    /// The queue before core has given a queue status. `upcoming` and `change`
    /// are as [`Self::open_with`] takes them.
    pub(super) async fn unread(
        upcoming: Option<Vec<BridgeQueueEntry>>,
        change: impl FnOnce(&mut FakeLibrary),
    ) -> Self {
        let mut window = ComponentWindow::open(|window, cx| {
            focus::bind_keys(cx);
            cx.set_reduce_motion(true);
            let theme = GpuiWindowTheme::fixed(
                GpuiTheme::resolve(Default::default(), WindowAppearance::Light),
                cx,
            );
            let strings = english().into_entity(cx);
            let root = cx.focus_handle();
            let stack = cx.new(|cx| {
                Presentations::new(root.clone(), theme.clone(), strings.clone(), true, window, cx)
            });
            Pane { root, stack, theme, opened: None }
        })
        .await;
        let mut fake = FakeLibrary::new("queue");
        fake.play = Some(Ok(BridgePlayOutcome::Playing));
        fake.queue_edit = Some(Ok(()));
        fake.queue_move = Some(Ok(Some(0)));
        fake.queue_add = Some(Ok(std::num::NonZeroU32::new(1)));
        fake.upcoming = upcoming.map(FakeUpcomingAnswer::Entries);
        fake.tracks_of_choices = Some(Ok(ELSEWHERE.map(str::to_owned).to_vec()));
        change(&mut fake);
        let upcoming = fake.upcoming_given.clone();
        let preset = fake.seed.as_ref().unwrap().saving.last_save_preset.clone();
        let handle = window.app.host.prepared(Arc::new(fake)).open(false).unwrap();
        let host = window.app.host.clone();
        let view = window.window;
        let made = Rc::new(RefCell::new(None));
        let shown = made.clone();
        let images_shown = Rc::new(RefCell::new(None));
        let made_images = images_shown.clone();
        let went = Rc::new(Cell::new(0));
        let going = went.clone();
        let bugs: Rc<RefCell<Option<BugReports>>> = Rc::default();
        let recorded = bugs.clone();
        window
            .app
            .cx
            .update(|cx| {
                view.update(cx, |pane, window, cx| {
                    let images = Arc::new(FakeImages::new(host.line.clone()));
                    for number in 1..=COVERS {
                        answer_numbered_cover(&images, number);
                    }
                    let actions = TrackActionsFixture::new(
                        handle,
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
                    let ui = actions.ui.clone();
                    let alert = actions.alert.clone();
                    let images = ImageStore::new(images, cx.background_executor().clone());
                    *made_images.borrow_mut() = Some(images.clone());
                    let now: LineNow = Rc::new(|| 0);
                    let report = Rc::new(move |bug: AppBug| match &*recorded.borrow() {
                        Some(reports) => reports.report("Main window", bug),
                        None => panic!("{bug}"),
                    });
                    let queue = cx.new(|cx| {
                        GpuiPlaybackQueue::new(
                            &store,
                            actions.actions.clone(),
                            queue,
                            images,
                            now,
                            report,
                            Rc::new(move |_, _| going.set(going.get() + 1)),
                            cx,
                        )
                    });
                    let tracks = ELSEWHERE.map(str::to_owned).to_vec();
                    let tracks =
                        TrackDragPayload::new(&actions.drags, tracks, BridgeTrackList::Release)
                            .expect("two tracks make a drag");
                    pane.opened = Some(Opened { queue, tracks: Rc::new(tracks) });
                    pane.root.focus(window, cx);
                    cx.notify();
                    *shown.borrow_mut() = Some((store, ui, alert));
                })
            })
            .unwrap();
        let (store, ui, alert) = made.borrow_mut().take().expect("the queue was made");
        let images: ImageStore<FakeImages> =
            images_shown.borrow_mut().take().expect("the queue was made");
        // A cover decodes off the app's thread, which a settle waits for.
        let decoding = images.clone();
        window.app.also_await(move |_| decoding.unanswered_images());
        let mut queue = Self { window, store, ui, went, alert, upcoming, images, bugs };
        queue.settle();
        queue
    }

    /// Decode each cover at the size a row draws it, ahead of a motion.
    pub(super) fn decode_covers(&mut self) {
        let scale = self.window.input.visual.update(|window, _| window.scale_factor());
        let executor = self.window.app.cx.executor();
        let covers = (1..=COVERS)
            .map(|number| BridgeCoverImageSource::Library { image: numbered_cover(number) });
        let app = &mut self.window.app;
        let side = GpuiTrackRow::COVER_SIZE;
        decode_covers(&self.images, covers, side, scale, &executor, || app.settle().unwrap());
    }

    /// Let the rows move and fade, which the window otherwise shows at once.
    pub(super) fn allow_motion(&mut self) {
        self.window.app.cx.update(|cx| cx.set_reduce_motion(false));
    }

    /// The table as the last layout pass laid it out.
    pub(super) fn laid_out(&mut self) -> BridgeQueueTable {
        self.table(|table| table.laid_out_table().expect("the table has laid out").clone())
    }

    /// Forget how the rows on screen looked at the last layout pass.
    pub(super) fn forget_looks(&mut self) {
        self.table(Table::forget_looks);
    }

    /// Record the bugs that the queue reports from now on.
    pub(super) fn record_bugs(&mut self) -> Arc<RecordingBugReporter> {
        let reporter = Arc::new(RecordingBugReporter::default());
        *self.bugs.borrow_mut() = Some(BugReports::new(reporter.clone()));
        reporter
    }

    /// What `take` gives of the queue's table.
    fn table<R>(&mut self, take: impl FnOnce(&mut Table) -> R) -> R {
        let view = self.window.window;
        self.window
            .app
            .cx
            .update(|cx| {
                view.update(cx, |pane, _, cx| {
                    let queue = &pane.opened.as_ref().expect("the queue shows").queue;
                    let table = queue.read(cx).table().clone();
                    table.update(cx, |table, _| take(table))
                })
            })
            .unwrap()
    }

    /// What the last frame draws of the queue: each row whose cover paints, by
    /// its entry's id, as its cover's box in the table and how opaque it paints.
    pub(super) fn frame(&mut self) -> BridgeFrame {
        let table = self.laid_out();
        let input = &mut self.window.input;
        let view = input.visual.debug_bounds("queue-table").expect("the table shows");
        let pictures = input.painted_pictures();
        let points = |pixels: Pixels| f64::from(f32::from(pixels));
        let mut items = HashMap::new();
        for (bounds, number, opacity) in pictures {
            if opacity == 0. {
                continue;
            }
            let rect = BridgeRect {
                left: points(bounds.left() - view.left()),
                top: points(bounds.top() - view.top()),
                width: points(bounds.size.width),
                height: points(bounds.size.height),
            };
            let item = BridgeFrameItem { rect, opacity: f64::from(opacity) };
            let drawn = items.insert(number.to_string(), item);
            assert!(drawn.is_none(), "row {number} paints twice");
        }
        BridgeFrame {
            offset: table.offset,
            content_height: table.content_height(),
            view_width: points(view.size.width),
            view_height: table.view_height,
            items,
        }
    }

    /// Show the window's next display frame. Whether the queue had asked for it.
    pub(super) fn next_frame(&mut self) -> bool {
        next_frame(&mut self.window.input.visual, FRAME)
    }

    /// Each display frame of the motion, until the queue asks for no more.
    pub(super) fn frames(&mut self) -> Vec<BridgeFrame> {
        let mut frames = Vec::new();
        while self.next_frame() {
            frames.push(self.frame());
            assert!(frames.len() < 240, "the rows do not come to rest");
        }
        frames
    }

    /// Core says Up next holds `up_next`, and whether a context plays, with no
    /// wait for what moves.
    pub(super) fn give(&mut self, up_next: Vec<BridgeQueueEntry>, has_context: bool) {
        let store = self.store.clone();
        self.window.app.cx.update(|cx| {
            store.update(cx, |store, cx| answer(store, up_next, has_context, false, cx));
        });
        self.window.app.cx.run_until_parked();
    }

    /// Core's queue status alone, which counts `up_next_count` entries in Up
    /// next while a context plays or not, with no wait for what moves.
    pub(super) fn give_status(&mut self, up_next_count: u32, has_context: bool, shuffled: bool) {
        let store = self.store.clone();
        self.window.app.cx.update(|cx| {
            store.update(cx, |store, cx| {
                store.apply_queue_status(status(up_next_count, has_context, shuffled), cx);
            });
        });
        self.window.app.cx.run_until_parked();
    }

    /// Core's Up next entries alone, with no wait for what moves.
    pub(super) fn give_up_next(&mut self, up_next: Vec<BridgeQueueEntry>) {
        let store = self.store.clone();
        self.window
            .app
            .cx
            .update(|cx| store.update(cx, |store, cx| store.apply_up_next(up_next, cx)));
        self.window.app.cx.run_until_parked();
    }

    /// Hand on each answer that core owes, with no wait for what moves.
    pub(super) fn hand_on(&mut self) {
        let line = self.window.app.host.line.clone();
        self.window.app.cx.run_until_parked();
        while line.hand_on_next() {
            self.window.app.cx.run_until_parked();
        }
    }

    /// The first and last places of the window that the latest call of `name`
    /// asked for: its last two arguments.
    pub(super) fn asked(&self, name: &str) -> (usize, usize) {
        let arguments = self.window.calls(name).pop().expect("a window was asked for");
        let places = arguments.strip_suffix(", keeps").unwrap_or(&arguments);
        let mut places = places.rsplit(", ").map(|place| place.parse().expect("a place"));
        let last = places.next().expect("a window's last place");
        (places.next().expect("a window's first place"), last)
    }

    /// Core says Up next holds `up_next`, and whether a context plays.
    pub(super) fn status(&mut self, up_next: Vec<BridgeQueueEntry>, has_context: bool) {
        let store = self.store.clone();
        self.window.app.cx.update(|cx| {
            store.update(cx, |store, cx| answer(store, up_next, has_context, false, cx));
        });
        self.settle();
    }

    /// Core could not read its queue status.
    pub(super) fn fail_status_read(&mut self) {
        let error = BridgeError::Diagnostic {
            category: BridgeErrorCategory::DatabaseBusy,
            detail: "Test read failure".into(),
        };
        let store = self.store.clone();
        self.window
            .app
            .cx
            .update(|cx| store.update(cx, |store, cx| store.fail_queue_status_read(error, cx)));
        self.settle();
    }

    /// Core says the track titled `title` plays.
    pub(super) fn plays(&mut self, title: &str) {
        self.reports(playing(title));
    }

    /// Core says playback is in `state`.
    pub(super) fn reports(&mut self, state: BridgePlaybackValueState) {
        let store = self.store.clone();
        self.window.app.cx.update(|cx| store.update(cx, |store, cx| store.apply(state, cx)));
        self.settle();
    }

    /// Where each button named `label` is.
    pub(super) fn buttons(&mut self, label: &str) -> Vec<Point<Pixels>> {
        self.window
            .input
            .painted_elements()
            .into_iter()
            .filter(|(role, name, _)| *role == Role::Button && name == label)
            .map(|(_, _, bounds)| bounds.center())
            .collect()
    }

    /// Where the button named `label` is, the first from the top.
    pub(super) fn button(&mut self, label: &str) -> Option<Point<Pixels>> {
        self.buttons(label)
            .into_iter()
            .min_by(|a, b| a.y.partial_cmp(&b.y).expect("a painted place"))
    }

    /// Press and release the button named `label`.
    pub(super) fn press(&mut self, label: &str) {
        let at = self.button(label).expect("the button shows");
        self.window.input.visual.simulate_click(at, Modifiers::none());
        self.settle();
    }

    /// Move the pointer over item `index`.
    pub(super) fn point_at(&mut self, index: usize) {
        let at = self.row(index).center();
        self.window.input.visual.simulate_mouse_move(at, None, Modifiers::none());
        self.settle();
    }

    /// Give the person's input, then core's answer, holding the draws to
    /// `budget`, and say what drew and rendered.
    pub(super) fn counted(
        &mut self,
        budget: WorkBudget,
        perform: impl FnOnce(&mut HarnessWindow),
        answer: impl FnOnce(&mut PlaybackStore, &mut Context<PlaybackStore>),
    ) -> HashMap<WindowId, WindowWork> {
        let (input, store) = (&mut self.window.input, &self.store);
        self.window.app.counted(budget, |app| {
            perform(input);
            app.settle().unwrap();
            app.cx.update(|cx| store.update(cx, answer));
        })
    }

    /// Drop what is dragged at `at`, holding the draws to the budget of the
    /// input `interaction`, which core answers with `answers` values.
    pub(super) fn drop_counted(
        &mut self,
        interaction: &'static str,
        answers: usize,
        at: Point<Pixels>,
    ) {
        self.counted(
            answered_input(interaction, answers),
            |window| window.visual.simulate_mouse_up(at, MouseButton::Left, Modifiers::none()),
            |_, _| {},
        );
    }

    pub(super) fn settle(&mut self) {
        self.window.app.settle().unwrap();
    }

    /// The titles of the entries on screen, from the top.
    pub(super) fn titles(&mut self) -> Vec<String> {
        let mut words = self.words();
        words.retain(|words| words.starts_with("Track "));
        words
    }

    /// The words on screen, from the top.
    pub(super) fn words(&mut self) -> Vec<String> {
        let mut texts = self.window.input.painted_texts();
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

    /// Drag the tracks from elsewhere to `end`, without letting go.
    pub(super) fn drag_tracks(&mut self, end: Point<Pixels>) {
        let visual = &mut self.window.input.visual;
        let start = visual.debug_bounds("tracks-elsewhere").expect("the tracks show").center();
        visual.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
        visual.simulate_mouse_move(
            start - point(px(8.), px(0.)),
            MouseButton::Left,
            Modifiers::none(),
        );
        visual.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
        self.settle();
    }

    /// Where the element named `name` is painted.
    pub(super) fn painted(&mut self, name: &str) -> Bounds<Pixels> {
        let found = self
            .window
            .input
            .painted_elements()
            .into_iter()
            .find(|(_, painted, _)| painted == name);
        found.unwrap_or_else(|| panic!("{name} shows")).2
    }

    /// Whether the last frame painted the drop line, a 2px bar in the accent
    /// colour.
    pub(super) fn shows_drop_line(&mut self) -> bool {
        let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
        let accent: Background = theme.accent().into();
        self.window.input.visual.update(|window, _| {
            let height = px(2.).scale(window.scale_factor());
            let quads = window.painted_quads();
            quads.iter().any(|quad| quad.background == accent && quad.bounds.size.height == height)
        })
    }

    /// Whether the last frame painted a placeholder row within `row`: its first
    /// line, a bar of 140 by 12.
    pub(super) fn shows_placeholder_in(&mut self, row: Bounds<Pixels>) -> bool {
        self.window.input.visual.update(|window, _| {
            let scale = window.scale_factor();
            let (bar, row) = (size(px(140.), px(12.)).scale(scale), row.scale(scale));
            let quads = window.painted_quads();
            quads.iter().any(|quad| quad.bounds.size == bar && row.contains(&quad.bounds.center()))
        })
    }

    pub(super) fn release(&mut self, at: Point<Pixels>) {
        self.window.input.visual.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        self.settle();
    }

    /// Open the menu of item `index`.
    pub(super) fn open_menu(&mut self, index: usize) {
        let at = self.row(index).center();
        let visual = &mut self.window.input.visual;
        visual.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        visual.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
        self.settle();
    }

    /// Choose the last line of the menu of item `index`, which takes its entry
    /// out of the queue.
    pub(super) fn remove_from_menu(&mut self, index: usize) {
        self.open_menu(index);
        self.window.input.shortcut("up");
        self.settle();
        self.window.input.shortcut("enter");
        self.settle();
    }

    pub(super) fn finish(self) {
        self.window.finish();
    }
}
