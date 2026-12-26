//! The now playing bar in a window over a fake core's reads and commands.

use std::{rc::Rc, sync::Arc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    diagnostics::BugReports,
    strings::Strings,
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeConfig, BridgeError, BridgePlaybackPauseReason, BridgePlaybackTimeline,
    BridgePlaybackValueState, BridgePlaybackValues, BridgeQueueStatus, BridgeRemotePlayback,
    BridgeRepeatMode, BridgeTimelinePoint, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    CastStart, CastStore, ImageStore, PlaybackSources, PlaybackStore, PreparedLibrary,
    QueueItemsAdded,
};
use bae_gpui_bae_kit_store::{PulledValues, UnansweredCount};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_fake_core::{
    fake_config, fake_current_track, FakeBridgeHost, FakeCast, FakeImages, FakeLibrary,
    FakePlayback, FakeQueue, OwedAnswers, PullQueue,
};
use bae_gpui_library_kit::{ListedTrackRow, QueueActions};
use bae_gpui_now_playing::{CastControls, GpuiNowPlayingBarContainer};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    drag_payload::{AlbumDragPayload, DragSession},
    ui_store::UiStore,
};
use gpui::{
    div, px, size, App, AppContext, Bounds, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Pixels, Point, Render, StatefulInteractiveElement, Styled, Window,
};

use crate::{
    component_window::ComponentWindow,
    followed_stores::{follow_playback, held_parts, stopped_sources, Followed},
    test_strings::english,
    track_actions::TrackActionsFixture,
    view_stage::Shown,
    FakeApp,
};

pub type Bar = GpuiNowPlayingBarContainer<FakePlayback, FakeCast, FakeImages>;

/// The row a test drags albums from.
pub const ALBUMS: &str = "albums-drag";

/// The playing track's id.
pub const PLAYING_TRACK: &str = "track-1";

/// The clock the seek bar's lines are read at, which stands.
const NOW: i64 = 1_800_000_000_000;

/// The window's content: the bar docked at the bottom, under the window's presentations.
pub struct BarHost {
    pub bar: Entity<Bar>,
    stack: Entity<Presentations>,
    root: FocusHandle,
    _followed: Followed,
    /// The albums a test drags, from a row above the bar.
    albums: Option<Rc<AlbumDragPayload>>,
}

impl Render for BarHost {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let albums = self.albums.clone().map(|albums| {
            div()
                .id(ALBUMS)
                .debug_selector(|| ALBUMS.into())
                .h(px(30.))
                .w(px(300.))
                .on_drag(albums, |_, _, _, cx| cx.new(|_| gpui::Empty))
        });
        let content = div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .justify_end()
            .children(albums)
            .child(self.bar.clone())
            .child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

/// What a test window gives the now playing bar beside its track actions.
pub struct BarParts {
    /// The store of what plays, which the bar shows.
    pub store: Entity<PlaybackStore>,
    pub cast_store: CastStore,
    /// The line of the bar's playback, queue and cast commands.
    pub calls: OwedAnswers,
    /// What playback answers each write with.
    pub write: Result<(), BridgeError>,
    pub casting_enabled: bool,
    pub unanswered: UnansweredCount,
    pub bugs: Arc<RecordingBugReporter>,
    pub strings: Entity<Strings>,
    pub stack: Entity<Presentations>,
    pub theme: Entity<GpuiWindowTheme>,
}

/// The now playing bar of a test window, whose track menu and drops act through `library`.
pub fn now_playing_bar(
    parts: BarParts,
    library: &TrackActionsFixture,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Bar> {
    let BarParts {
        store,
        cast_store,
        calls,
        write,
        casting_enabled,
        unanswered,
        bugs,
        strings,
        stack,
        theme,
    } = parts;
    let config =
        cx.new(|_| BridgeConfig { cast_enabled: casting_enabled, ..fake_config("library") });
    let cast =
        Arc::new(FakeCast { line: calls.clone(), outcome: Some(Ok(())), ..Default::default() });
    let start =
        cx.new(|_| CastStart::new(cast.clone(), unanswered.clone(), |error, _| panic!("{error}")));
    let cast = CastControls::new(
        cast,
        cast_store.clone(),
        start,
        stack.clone(),
        theme.clone(),
        strings.clone(),
    );
    let images = ImageStore::new(
        Arc::new(FakeImages::new(OwedAnswers::default())),
        cx.background_executor().clone(),
    );
    let queue_actions = QueueActions::new(
        library.library.clone(),
        library.ui.clone(),
        strings.clone(),
        store.clone(),
        library.drags.clone(),
        unanswered.clone(),
    );
    let actions = library.actions.clone();
    let playback = Arc::new(FakePlayback {
        line: calls.clone(),
        write: Some(write),
        play: None,
        settings: None,
    });
    let queue = Arc::new(FakeQueue { line: calls, edit: Some(Ok(())), ..Default::default() });
    cx.new(|cx| {
        Bar::new(
            store,
            config,
            library.ui.clone(),
            stack,
            cast_store,
            cast,
            images,
            playback,
            queue,
            unanswered,
            BugReports::new(bugs),
            Rc::new(move |view, track, focus, anchor| {
                actions.attach_menu(view, ListedTrackRow::Playing(track), focus, anchor)
            }),
            Rc::new(move |dropped, window, cx| queue_actions.add_dropped(&dropped, window, cx)),
            Rc::new(|| NOW),
            strings,
            theme,
            window,
            cx,
        )
    })
}

/// How the bar opens.
pub struct BarSetup {
    /// What playback is doing at the first read.
    pub state: BridgePlaybackValueState,
    /// Where the playing track is.
    pub position_ms: i64,
    /// The repeat mode of the first queue status.
    pub repeat_mode: BridgeRepeatMode,
    pub casting_enabled: bool,
    /// What playback answers each write with.
    pub write: Result<(), BridgeError>,
    /// What the fake library answers.
    pub library: fn(&mut FakeLibrary),
    /// The shares of the playing track that are here, when core has fed them.
    pub parts_here: Option<&'static [(f64, f64)]>,
}

impl Default for BarSetup {
    fn default() -> Self {
        Self {
            state: paused_track(PLAYING_TRACK),
            position_ms: 5_000,
            repeat_mode: BridgeRepeatMode::Off,
            casting_enabled: true,
            write: Ok(()),
            library: |_| {},
            parts_here: None,
        }
    }
}

/// The track `id`, paused by the person.
pub fn paused_track(id: &str) -> BridgePlaybackValueState {
    BridgePlaybackValueState::Paused {
        track: fake_current_track(id),
        reason: BridgePlaybackPauseReason::Manual,
    }
}

/// The track `id`, playing.
pub fn playing_track(id: &str) -> BridgePlaybackValueState {
    BridgePlaybackValueState::Playing { track: fake_current_track(id) }
}

/// Core's playback values while this device plays `state`.
pub fn playback_values(state: BridgePlaybackValueState) -> BridgePlaybackValues {
    BridgePlaybackValues {
        state,
        volume: 0.25,
        is_muted: false,
        remote: BridgeRemotePlayback::Local,
        failure: None,
    }
}

/// Core's queue status with `shuffled` and `repeat_mode`, over an empty queue.
pub fn queue_status_of(shuffled: bool, repeat_mode: BridgeRepeatMode) -> BridgeQueueStatus {
    BridgeQueueStatus {
        context: None,
        shuffled,
        repeat_mode,
        has_next: true,
        has_previous: true,
        up_next_count: 0,
        is_empty: true,
    }
}

/// The line of the track `id`, standing at `position_ms` of its three minutes.
pub fn line_of_track(id: &str, position_ms: i64, seeks: u64) -> BridgePlaybackTimeline {
    BridgePlaybackTimeline {
        library: Some(BridgeTimelinePoint {
            track_id: id.into(),
            position_ms,
            duration_ms: Some(180_000),
            moving: false,
            at_ms: NOW,
            seeks,
        }),
        preview: None,
    }
}

/// A window of the bar, the fake's reads it shows and the calls its controls make.
pub struct BarWindow {
    pub window: ComponentWindow<BarHost>,
    /// The line of the playback, queue and cast commands. The library's calls are the fake
    /// app's.
    pub calls: OwedAnswers,
    /// The line of the reads, which hands on one answer at a time.
    pub reads: OwedAnswers,
    pub values: Arc<PullQueue<BridgePlaybackValues>>,
    pub queue_status: Arc<PullQueue<BridgeQueueStatus>>,
    pub timeline: Arc<PullQueue<BridgePlaybackTimeline>>,
    pub store: Entity<PlaybackStore>,
    pub strings: Entity<Strings>,
    pub cast: CastStore,
    pub ui: Entity<UiStore>,
    pub alert: Entity<AppErrorAlert>,
    /// The drags of the open library, which the queue button takes.
    pub drags: Rc<DragSession>,
    pub bugs: Arc<RecordingBugReporter>,
    /// The operations of the reads that failed.
    pub failed_reads: Rc<std::cell::RefCell<Vec<&'static str>>>,
}

impl BarWindow {
    pub async fn open(setup: BarSetup) -> Self {
        let BarSetup {
            state,
            position_ms,
            repeat_mode,
            casting_enabled,
            write,
            library,
            parts_here,
        } = setup;
        let calls = OwedAnswers::default();
        let reads = OwedAnswers::default();
        let values = PullQueue::new(&reads, "subscribe_playback_values");
        values.owe(Ok(playback_values(state.clone())));
        let queue_status = PullQueue::new(&reads, "subscribe_queue_status");
        queue_status.owe(Ok(queue_status_of(false, repeat_mode)));
        let timeline = PullQueue::new(&reads, "subscribe_playback_timeline");
        timeline.owe(Ok(line_of_track(PLAYING_TRACK, position_ms, 0)));
        let sources = PlaybackSources {
            values: PulledValues::map(values.clone(), std::convert::identity),
            queue_status: PulledValues::map(queue_status.clone(), std::convert::identity),
            timeline: PulledValues::map(timeline.clone(), std::convert::identity),
            ..stopped_sources()
        };

        let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let mut fake = FakeLibrary::new("tracks");
        library(&mut fake);
        let preset = fake.seed.as_ref().expect("a seeded library").saving.last_save_preset.clone();
        let handle = app.host.prepared(Arc::new(fake)).open(false).expect("the library opens");
        let bugs = Arc::new(RecordingBugReporter::default());
        let made = Rc::new(std::cell::RefCell::new(None));
        let parts = made.clone();
        let (line, commands, reporter) = (reads.clone(), calls.clone(), bugs.clone());
        let failed_reads = Rc::<std::cell::RefCell<Vec<&'static str>>>::default();
        let failures = failed_reads.clone();
        let window = ComponentWindow::open_in(app, move |window, cx| {
            let theme = GpuiTheme::resolve(Default::default(), window.appearance());
            let theme = GpuiWindowTheme::fixed(theme, cx);
            let root = cx.focus_handle();
            window.focus(&root, cx);
            let strings = english().into_entity(cx);
            let stack = cx.new(|cx| {
                Presentations::new(root.clone(), theme.clone(), strings.clone(), true, window, cx)
            });
            let library =
                TrackActionsFixture::new(handle, preset, stack.clone(), theme.clone(), window, cx);
            let unanswered = UnansweredCount::default();
            let followed = follow_playback(
                sources,
                &line,
                &unanswered,
                move |operation, _, _| failures.borrow_mut().push(operation),
                cx,
            );
            let store = followed.stores.playback.clone();
            let bar = now_playing_bar(
                BarParts {
                    store: store.clone(),
                    cast_store: followed.stores.cast.clone(),
                    calls: commands,
                    write,
                    casting_enabled,
                    unanswered,
                    bugs: reporter,
                    strings: strings.clone(),
                    stack: stack.clone(),
                    theme,
                },
                &library,
                window,
                cx,
            );
            parts.replace(Some((
                store,
                strings,
                followed.stores.cast.clone(),
                library.ui,
                library.alert,
                library.drags,
                followed.buffered.clone(),
            )));
            BarHost { bar, stack, root, _followed: followed, albums: None }
        })
        .await;
        let mut window = window;
        // The main window's minimum width.
        window.input.resize(size(px(900.), px(600.)));
        window.app.settle().expect("the window settles");
        for read in
            ["subscribe_playback_values", "subscribe_queue_status", "subscribe_playback_timeline"]
        {
            assert!(reads.hand_on(read), "{read} owes its first answer");
            window.app.settle().expect("the window settles");
        }
        let (store, strings, cast, ui, alert, drags, buffered) =
            made.take().expect("the window made its parts");
        if let Some(spans) = parts_here {
            buffered.owe(Ok(held_parts(PLAYING_TRACK, Some(spans))));
            assert!(reads.hand_on("feed_track_buffered"), "the bar does not read the parts");
            window.app.settle().expect("the window settles");
        }
        Self {
            window,
            calls,
            reads,
            values,
            queue_status,
            timeline,
            store,
            strings,
            cast,
            ui,
            alert,
            drags,
            bugs,
            failed_reads,
        }
    }

    /// Core adds `count` tracks to Up Next.
    pub fn added(&mut self, count: u32) {
        let store = self.store.clone();
        self.window.app.cx.update(|cx: &mut App| {
            store.update(cx, |_, cx| {
                cx.emit(QueueItemsAdded(
                    std::num::NonZeroU32::new(count).expect("an add of none publishes nothing"),
                ))
            })
        });
        self.window.app.cx.run_until_parked();
    }

    /// Show a row above the bar that drags `albums`.
    pub fn show_albums(&mut self, albums: AlbumDragPayload) {
        self.window.update("Show the albums", |host, _, cx| {
            host.albums = Some(Rc::new(albums));
            cx.notify();
        });
    }

    /// What the window shows.
    pub fn shown(&mut self) -> Shown {
        Shown::painted(&mut self.window.input)
    }

    /// The window's accessibility nodes of `role`, as each one's name and value.
    pub fn accessible(&mut self, role: &str) -> Vec<(String, Option<String>)> {
        self.window.input.activate_accessibility();
        self.window.app.settle().expect("the window settles");
        let tree = self.window.input.tree();
        tree["nodes"]
            .as_object()
            .expect("GPUI reports nodes")
            .values()
            .filter(|node| node["aria"]["role"] == role)
            .map(|node| {
                let name = node["aria"]["label"].as_str().expect("the node has a name").to_owned();
                (name, node["aria"]["value"].as_str().map(str::to_owned))
            })
            .collect()
    }

    /// The box of the control named `name`.
    pub fn bounds_of(&mut self, name: &str) -> Bounds<Pixels> {
        let painted = self.window.input.painted_semantics();
        let named = painted.iter().find(|(semantics, _)| semantics.label.as_deref() == Some(name));
        let (_, bounds) = named.unwrap_or_else(|| panic!("no control is named {name}"));
        *bounds
    }

    /// The middle of the control named `name`, where a test presses it.
    pub fn middle_of(&mut self, name: &str) -> Point<Pixels> {
        self.bounds_of(name).center()
    }

    /// The window's content to click and press in.
    pub fn input(&mut self) -> &mut HarnessWindow {
        &mut self.window.input
    }

    pub fn finish(self) {
        self.window.finish();
    }
}
