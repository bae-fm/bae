//! The now-playing bar's controls and the side pane's playlists, over a fake core.

mod list_resize_tests;
mod mac_playback_cast_pin_tests;
mod now_playing_output_tests;
mod now_playing_settings_tests;
mod now_playing_storage_wait_tests;
mod playback_progress_view_tests;
mod playlist_interaction_tests;

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    strings::Strings, theme::GpuiTheme, BridgeLoadingTrack, BridgePlaybackPauseReason,
    BridgePlaybackValueState, BridgePlaybackValues, BridgeQueueStatus, BridgeRemotePlayback,
    BridgeRepeatMode,
};
use bae_gpui_bae_kit_services::{NowPlaying, Playback, PlaybackSources, Queue};
use bae_gpui_bae_kit_store::{PulledValues, UnansweredCount};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter};
use bae_gpui_fake_core::{fake_current_track, FakePlayback, FakeQueue, OwedAnswers, PullQueue};
use bae_gpui_now_playing::GpuiTransport;
use gpui::{
    div, App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled,
    Window,
};

use crate::{
    component_window::ComponentWindow,
    followed_stores::{follow_playback, no_failure, stopped_sources, Followed},
    test_strings::english,
};

/// The transport as the now-playing bar hosts it, over a fake core's reads and commands.
struct Transport {
    /// The stores, and what keeps their reads running.
    followed: Followed,
    playback: Arc<FakePlayback>,
    queue: Arc<FakeQueue>,
    theme: GpuiTheme,
    strings: Entity<Strings>,
    root: FocusHandle,
}

impl Transport {
    /// A transport that reads `sources` on `reads`, and whose commands `calls` records.
    fn new(
        sources: PlaybackSources,
        reads: &OwedAnswers,
        calls: OwedAnswers,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let followed = follow_playback(sources, reads, &UnansweredCount::default(), no_failure, cx);
        cx.observe(&followed.stores.playback, |_, _, cx| cx.notify()).detach();
        let root = cx.focus_handle();
        window.focus(&root, cx);
        Self {
            followed,
            playback: Arc::new(FakePlayback {
                line: calls.clone(),
                write: Some(Ok(())),
                ..Default::default()
            }),
            queue: Arc::new(FakeQueue { line: calls, edit: Some(Ok(())), ..Default::default() }),
            theme: GpuiTheme::resolve(Default::default(), window.appearance()),
            strings: cx.new(|_| english()),
            root,
        }
    }
}

impl Render for Transport {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let store = self.followed.stores.playback.read(cx);
        let now_playing = store.now_playing().read(cx);
        let (is_playing, waits_on_storage) =
            (now_playing.is_playing(), now_playing.waits_for_audio());
        let shuffled = store.shuffled(cx);
        let repeat_mode = store.settings(cx).map(|settings| settings.repeat_mode);
        let playback = self.playback.clone();
        let (next, previous) = (self.playback.clone(), self.playback.clone());
        let (queue, repeat) = (self.queue.clone(), self.playback.clone());
        let transport = GpuiTransport {
            is_playing,
            waits_on_storage,
            shuffled,
            repeat_mode,
            on_set_playing: Rc::new(
                move |playing, _, _| {
                    if playing {
                        playback.resume()
                    } else {
                        playback.pause()
                    }
                },
            ),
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

fn playing() -> BridgePlaybackValueState {
    BridgePlaybackValueState::Playing { track: fake_current_track("track-1") }
}

/// Core's playback values while this device plays `state`.
fn values(state: BridgePlaybackValueState) -> BridgePlaybackValues {
    BridgePlaybackValues {
        state,
        volume: 0.7,
        is_muted: false,
        remote: BridgeRemotePlayback::Local,
        failure: None,
    }
}

/// A window of the transport, the fake's reads it shows and the calls its controls make.
struct Stage {
    window: ComponentWindow<Transport>,
    calls: OwedAnswers,
    /// The line of the reads, which hands on one answer at a time.
    reads: OwedAnswers,
    values: Arc<PullQueue<BridgePlaybackValues>>,
    queue_status: Arc<PullQueue<BridgeQueueStatus>>,
}

async fn open(state: BridgePlaybackValueState, mode: BridgeRepeatMode) -> Stage {
    let calls = OwedAnswers::default();
    let reads = OwedAnswers::default();
    let playback_values = PullQueue::new(&reads, "subscribe_playback_values");
    playback_values.owe(Ok(values(state)));
    let queue_status = PullQueue::new(&reads, "subscribe_queue_status");
    queue_status.owe(Ok(status(mode)));
    let sources = PlaybackSources {
        values: PulledValues::map(playback_values.clone(), std::convert::identity),
        queue_status: PulledValues::map(queue_status.clone(), std::convert::identity),
        ..stopped_sources()
    };
    let (line, commands) = (reads.clone(), calls.clone());
    let window = ComponentWindow::open(move |window, cx| {
        Transport::new(sources, &line, commands, window, cx)
    })
    .await;
    for read in ["subscribe_playback_values", "subscribe_queue_status"] {
        assert!(reads.hand_on(read), "{read} owes its first answer");
        window.app.settle().unwrap();
    }
    Stage { window, calls, reads, values: playback_values, queue_status }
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
