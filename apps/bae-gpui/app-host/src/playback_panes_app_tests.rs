//! The now-playing bar's controls over a fake playback.

mod mac_playback_cast_pin_tests;
mod now_playing_output_tests;
mod now_playing_settings_tests;
mod now_playing_storage_wait_tests;

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    strings::Strings, theme::GpuiTheme, BridgeLoadingTrack, BridgePlaybackPauseReason,
    BridgePlaybackValueState, BridgeQueueStatus, BridgeRepeatMode, BridgeTrackBufferedChange,
};
use bae_gpui_bae_kit_services::{NowPlaying, Playback, PlaybackStore, Queue};
use bae_gpui_bae_kit_store::{LatestStream, UnansweredCount};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter};
use bae_gpui_fake_core::{fake_current_track, FakePlayback, FakeQueue, FakeStream, OwedAnswers};
use bae_gpui_now_playing::GpuiTransport;
use gpui::{
    div, App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled,
    Window,
};

use crate::{component_window::ComponentWindow, test_strings::english};

/// The transport as the now-playing bar hosts it, over a playback store and a fake core.
struct Transport {
    store: Entity<PlaybackStore>,
    playback: Arc<FakePlayback>,
    queue: Arc<FakeQueue>,
    theme: GpuiTheme,
    strings: Entity<Strings>,
    root: FocusHandle,
}

impl Transport {
    fn new(
        state: BridgePlaybackValueState,
        mode: BridgeRepeatMode,
        line: OwedAnswers,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let store = store(cx);
        store.update(cx, |store, cx| {
            store.apply(state, cx);
            store.apply_level(0.7, false, cx);
            store.apply_queue_status(status(mode), cx);
        });
        cx.observe(&store, |_, _, cx| cx.notify()).detach();
        let root = cx.focus_handle();
        window.focus(&root, cx);
        Self {
            store,
            playback: Arc::new(FakePlayback {
                line: line.clone(),
                write: Some(Ok(())),
                ..Default::default()
            }),
            queue: Arc::new(FakeQueue { line, edit: Some(Ok(())), ..Default::default() }),
            theme: GpuiTheme::resolve(Default::default(), window.appearance()),
            strings: cx.new(|_| english()),
            root,
        }
    }
}

impl Render for Transport {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let store = self.store.read(cx);
        let now_playing = store.now_playing().read(cx);
        let (is_playing, waits_on_storage) =
            (now_playing.is_playing(), now_playing.waits_for_audio());
        let shuffled = store.shuffled(cx);
        let repeat_mode = store.settings(cx).map(|settings| settings.repeat_mode);
        let (playback, store) = (self.playback.clone(), self.store.clone());
        let (next, previous) = (self.playback.clone(), self.playback.clone());
        let (queue, repeat) = (self.queue.clone(), self.playback.clone());
        let transport = GpuiTransport {
            is_playing,
            waits_on_storage,
            shuffled,
            repeat_mode,
            on_play_pause: Rc::new(move |_, cx| {
                playback.play_pause(store.read(cx).now_playing().read(cx))
            }),
            on_next: Rc::new(move |_, _| next.next_track()),
            on_previous: Rc::new(move |_, _| previous.previous_track()),
            on_set_shuffle: Rc::new(move |on, _, cx| sent(queue.clone().set_shuffle(on), cx)),
            on_set_repeat_mode: Rc::new(move |mode, _, cx| {
                sent(repeat.clone().set_repeat_mode(mode), cx)
            }),
            theme: self.theme,
            strings: self.strings.clone(),
        };
        ViewWorkCounter::root(
            focus::window_root(div().size_full().child(transport), &self.root),
            cx,
        )
    }
}

/// Send a command whose answer the fake gives at once.
fn sent(
    command: impl std::future::Future<Output = Result<(), bae_gpui_bae_kit::BridgeError>> + 'static,
    cx: &mut App,
) {
    cx.foreground_executor()
        .spawn(async move { command.await.expect("the fake accepts the command") })
        .detach();
}

/// A store no read writes into, whose buffered feed stays out of the controls' calls.
fn store(cx: &mut App) -> Entity<PlaybackStore> {
    let feed_calls = OwedAnswers::default();
    let (track_buffered, _feed) = LatestStream::track_buffered(
        FakeStream::<BridgeTrackBufferedChange>::new(&feed_calls, "feed_track_buffered"),
        |error, _| panic!("the buffered feed failed ({error})"),
        cx,
    );
    cx.new(|cx| {
        PlaybackStore::new(
            track_buffered,
            UnansweredCount::default(),
            |error| panic!("an upcoming read did not close ({error})"),
            cx,
        )
    })
}

fn status(repeat_mode: BridgeRepeatMode) -> BridgeQueueStatus {
    BridgeQueueStatus {
        context: None,
        shuffled: false,
        repeat_mode,
        has_next: false,
        has_previous: false,
        up_next_count: 0,
        is_empty: true,
    }
}

/// A track that loads and waits on storage.
fn waiting() -> BridgePlaybackValueState {
    BridgePlaybackValueState::Loading {
        track: BridgeLoadingTrack::Prepared { track: fake_current_track("track-1") },
        waits_on_storage: true,
    }
}

fn paused() -> BridgePlaybackValueState {
    BridgePlaybackValueState::Paused {
        track: fake_current_track("track-1"),
        reason: BridgePlaybackPauseReason::Manual,
    }
}

/// A window of the transport, and the calls its controls make.
async fn open(
    state: BridgePlaybackValueState,
    mode: BridgeRepeatMode,
) -> (ComponentWindow<Transport>, OwedAnswers) {
    let line = OwedAnswers::default();
    let calls = line.clone();
    let window =
        ComponentWindow::open(move |window, cx| Transport::new(state, mode, line, window, cx))
            .await;
    (window, calls)
}

/// The window's accessibility nodes of `role`, as each one's name and value.
fn nodes(window: &mut ComponentWindow<Transport>, role: &str) -> Vec<(String, Option<String>)> {
    window.input.activate_accessibility();
    window.app.settle().unwrap();
    let tree = window.input.tree();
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
