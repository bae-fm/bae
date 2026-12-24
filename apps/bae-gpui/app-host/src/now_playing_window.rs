//! The now playing bar in a window over a fake core's reads and commands.

use std::{rc::Rc, sync::Arc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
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
    div, px, App, AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Render, StatefulInteractiveElement, Styled, Window,
};

use crate::{
    component_window::ComponentWindow,
    followed_stores::{follow_playback, stopped_sources, Followed},
    test_strings::english,
    track_actions::TrackActionsFixture,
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

/// How the bar opens.
pub struct BarSetup {
    /// What playback is doing at the first read.
    pub state: BridgePlaybackValueState,
    /// Where the playing track is; `None` until the track reports a position.
    pub position_ms: Option<i64>,
    pub casting_enabled: bool,
    /// What playback answers each write with.
    pub write: Result<(), BridgeError>,
    /// What the fake library answers.
    pub library: fn(&mut FakeLibrary),
}

impl Default for BarSetup {
    fn default() -> Self {
        Self {
            state: paused_track(PLAYING_TRACK),
            position_ms: Some(5_000),
            casting_enabled: true,
            write: Ok(()),
            library: |_| {},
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
    pub config: Entity<BridgeConfig>,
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
        let BarSetup { state, position_ms, casting_enabled, write, library } = setup;
        let calls = OwedAnswers::default();
        let reads = OwedAnswers::default();
        let values = PullQueue::new(&reads, "subscribe_playback_values");
        values.owe(Ok(playback_values(state.clone())));
        let queue_status = PullQueue::new(&reads, "subscribe_queue_status");
        queue_status.owe(Ok(BridgeQueueStatus {
            context: None,
            shuffled: false,
            repeat_mode: BridgeRepeatMode::Off,
            has_next: true,
            has_previous: true,
            up_next_count: 0,
            is_empty: true,
        }));
        let timeline = PullQueue::new(&reads, "subscribe_playback_timeline");
        timeline.owe(Ok(match position_ms {
            Some(position_ms) => line_of_track(PLAYING_TRACK, position_ms, 0),
            None => BridgePlaybackTimeline { library: None, preview: None },
        }));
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
        let host = app.host.clone();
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
            let strings = cx.new(|_| english());
            let stack = cx.new(|cx| {
                Presentations::new(root.clone(), theme.clone(), strings.clone(), true, window, cx)
            });
            let library = TrackActionsFixture::new(
                handle,
                host,
                preset,
                stack.clone(),
                theme.clone(),
                window,
                cx,
            );
            let unanswered = UnansweredCount::default();
            let followed = follow_playback(
                sources,
                &line,
                &unanswered,
                move |operation, _, _| failures.borrow_mut().push(operation),
                cx,
            );
            let store = followed.stores.playback.clone();
            let config = cx
                .new(|_| BridgeConfig { cast_enabled: casting_enabled, ..fake_config("library") });
            let cast = Arc::new(FakeCast {
                line: commands.clone(),
                outcome: Some(Ok(())),
                ..Default::default()
            });
            let start = cx.new(|_| {
                CastStart::new(cast.clone(), unanswered.clone(), |error, _| panic!("{error}"))
            });
            let cast = CastControls::new(
                cast,
                followed.stores.cast.clone(),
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
            let cast_store = followed.stores.cast.clone();
            let playback =
                Arc::new(FakePlayback { line: commands.clone(), write: Some(write), play: None });
            let queue =
                Arc::new(FakeQueue { line: commands, edit: Some(Ok(())), ..Default::default() });
            let bar = cx.new(|cx| {
                Bar::new(
                    store.clone(),
                    config.clone(),
                    library.ui.clone(),
                    cast_store,
                    cast,
                    images,
                    playback,
                    queue,
                    unanswered,
                    reporter,
                    Rc::new(move |view, track, focus, anchor| {
                        actions.attach_menu(view, ListedTrackRow::Playing(track), focus, anchor)
                    }),
                    Rc::new(move |dropped, window, cx| {
                        queue_actions.add_dropped(&dropped, window, cx)
                    }),
                    Rc::new(|| NOW),
                    strings,
                    theme,
                    window,
                    cx,
                )
            });
            parts.replace(Some((
                store,
                config,
                followed.stores.cast.clone(),
                library.ui,
                library.alert,
                library.drags,
            )));
            BarHost { bar, stack, root, _followed: followed, albums: None }
        })
        .await;
        for read in
            ["subscribe_playback_values", "subscribe_queue_status", "subscribe_playback_timeline"]
        {
            assert!(reads.hand_on(read), "{read} owes its first answer");
            window.app.settle().expect("the window settles");
        }
        let (store, config, cast, ui, alert, drags) =
            made.take().expect("the window made its parts");
        Self {
            window,
            calls,
            reads,
            values,
            queue_status,
            timeline,
            store,
            config,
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

    /// The window's content to click and press in.
    pub fn input(&mut self) -> &mut HarnessWindow {
        &mut self.window.input
    }

    pub fn finish(self) {
        self.window.finish();
    }
}
