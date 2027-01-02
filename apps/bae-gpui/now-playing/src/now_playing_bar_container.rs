//! The now playing bar over the stores: the Mac's `MacNowPlayingBarContainer`. Each part is a
//! view of its own over what it shows, so that a new playback line renders the seek bar alone.

use std::{future::Future, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports,
    line_clock::LineNow,
    strings::Strings,
    theme::{GpuiWindowTheme, ThemeSize},
    BridgeConfig, BridgeError,
};
use bae_gpui_bae_kit_services::{
    Cast, CastStore, ImageCore, ImageStore, NowPlaying, Playback, PlaybackStore, Queue,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, Presentations, WindowAction};
use bae_gpui_services::{
    now_playing_navigation_action::NowPlayingNavigationAction,
    ui_store::{self, UiStore},
};
use gpui::{
    px, App, AppContext, Context, Entity, IntoElement, Pixels, Render, StyleRefinement, Styled,
    Window, WindowId,
};

use crate::{
    now_playing_bar::GpuiNowPlayingBar,
    queue_button::{DropOnQueue, GpuiQueueButton},
    track_button::{PlayingTrackMenu, TrackButton},
    transport_controls::{TransportActions, TransportControls},
    volume_slider::volume_controls_width,
    CastControls, GpuiCastButton, GpuiPlaybackProgress, GpuiVolumeSlider,
};

/// The transport's height, which is Play's.
const TRANSPORT_HEIGHT: Pixels = px(48.);
const SEEK_HEIGHT: Pixels = px(20.);

/// What the layout around the parts shows.
#[derive(PartialEq)]
struct Shown {
    casting_enabled: bool,
    /// Whether playback is on a receiver that takes no volume from bae, whose line is as wide
    /// as its name.
    volume_on_receiver: bool,
    /// Whether the read of playback failed, whose notice in the track's place is as tall as
    /// its words.
    read_failed: bool,
}

pub struct GpuiNowPlayingBarContainer<P: Playback, C: Cast, H: ImageCore> {
    track: Entity<TrackButton<H>>,
    transport: Entity<TransportControls>,
    progress: Entity<GpuiPlaybackProgress>,
    queue: Entity<GpuiQueueButton>,
    volume: Entity<GpuiVolumeSlider<P>>,
    cast: CastControls<C>,
    cast_store: CastStore,
    config: Entity<BridgeConfig>,
    store: Entity<PlaybackStore>,
    shown: Shown,
    theme: Entity<GpuiWindowTheme>,
}

/// Runs the calls the person makes on the bar, and shows why one failed.
#[derive(Clone)]
struct Calls {
    ui: Entity<UiStore>,
    strings: Entity<Strings>,
    unanswered: UnansweredCount,
    window: WindowId,
}

impl Calls {
    fn run(&self, call: impl Future<Output = Result<(), BridgeError>> + 'static, cx: &mut App) {
        let Self { ui, strings, unanswered, window } = self;
        ui_store::run_command(unanswered, ui, strings, *window, call, cx, |(), _| ()).detach();
    }
}

impl<P: Playback, C: Cast, H: ImageCore> GpuiNowPlayingBarContainer<P, C, H> {
    /// The bar over the stores it reads and the services it calls. `stack` is the window's,
    /// `cast` is the Play on control's sources, `track_menu` adds the playing track's menu to its
    /// button,
    /// `on_drop_on_queue` queues what was dropped on the Queue button, and `now` is the time the
    /// seek bar's lines are read at.
    pub fn new<Q: Queue>(
        store: Entity<PlaybackStore>,
        config: Entity<BridgeConfig>,
        ui: Entity<UiStore>,
        stack: Entity<Presentations>,
        cast_store: CastStore,
        cast: CastControls<C>,
        images: ImageStore<H>,
        playback: Arc<P>,
        queue: Arc<Q>,
        unanswered: UnansweredCount,
        bugs: BugReports,
        track_menu: PlayingTrackMenu,
        on_drop_on_queue: DropOnQueue,
        now: LineNow,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let calls = Calls {
            ui: ui.clone(),
            strings: strings.clone(),
            unanswered: unanswered.clone(),
            window: window.window_handle().window_id(),
        };

        let track = {
            let bugs = bugs.clone();
            let navigation = NowPlayingNavigationAction::new(
                store.clone(),
                ui.clone(),
                strings.clone(),
                Rc::new(move |detail| bugs.report("Go to Now Playing", detail)),
            );
            let playing = store.clone();
            let open: WindowAction = Rc::new(move |window, cx| {
                if navigation.is_enabled(cx) {
                    navigation.perform(window, cx);
                } else {
                    let state = playing.read(cx).now_playing().read(cx);
                    let track = state.current_track().map(|track| track.id);
                    tracing::debug!(
                        "skipping Go to Now Playing: the library has no row for track {track:?}"
                    );
                }
            });
            cx.new(|cx| {
                TrackButton::new(
                    store.clone(),
                    images,
                    track_menu,
                    open,
                    stack,
                    strings.clone(),
                    theme.clone(),
                    cx,
                )
            })
        };
        let actions = transport_actions(&store, &playback, queue, &calls);
        let transport = cx.new(|cx| {
            TransportControls::new(store.clone(), actions, strings.clone(), theme.clone(), cx)
        });
        let progress = {
            let (seeks, choices, choice_calls) =
                (playback.clone(), playback.clone(), calls.clone());
            let seek_bugs = bugs.clone();
            cx.new(|cx| {
                GpuiPlaybackProgress::new(
                    &store,
                    &config,
                    strings.clone(),
                    theme.clone(),
                    now,
                    Rc::new(move |detail| seek_bugs.report("Seek bar", detail)),
                    move |ratio, _| seeks.seek_by_ratio(ratio),
                    move |show, cx| {
                        choice_calls.run(choices.clone().set_show_remaining_time(show), cx)
                    },
                    cx,
                )
            })
        };
        let queue_button = cx.new(|cx| {
            GpuiQueueButton::new(ui, &store, on_drop_on_queue, strings.clone(), theme.clone(), cx)
        });
        let volume = {
            let (calls, mute_calls, mutes) = (calls.clone(), calls.clone(), playback.clone());
            cx.new(|cx| {
                GpuiVolumeSlider::new(
                    &store,
                    cast_store.clone(),
                    playback,
                    unanswered,
                    move |error, cx| {
                        let shown = bugs.report_if_bug(
                            "set the volume",
                            "Playback did not store the volume",
                            &error,
                            calls.strings.read(cx),
                        );
                        if let Some(shown) = shown {
                            calls.ui.update(cx, |ui, cx| {
                                ui.show_error(calls.window, shown, None, cx);
                            });
                        }
                    },
                    move |muted, cx| mute_calls.run(mutes.clone().set_muted(muted), cx),
                    strings.clone(),
                    theme.clone(),
                    cx,
                )
            })
        };

        cx.observe(&config, |bar, _, cx| bar.follow(cx)).detach();
        cx.observe(cast_store.status(), |bar, _, cx| bar.follow(cx)).detach();
        let failure = store.read(cx).values_read_failure().clone();
        cx.observe(&failure, |bar, _, cx| bar.follow(cx)).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        let shown = Shown::read(&config, &cast_store, &store, cx);
        Self {
            track,
            transport,
            progress,
            queue: queue_button,
            volume,
            cast,
            cast_store,
            config,
            store,
            shown,
            theme,
        }
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let shown = Shown::read(&self.config, &self.cast_store, &self.store, cx);
        if self.shown != shown {
            self.shown = shown;
            cx.notify();
        }
    }
}

impl Shown {
    fn read(
        config: &Entity<BridgeConfig>,
        cast: &CastStore,
        store: &Entity<PlaybackStore>,
        cx: &App,
    ) -> Self {
        Self {
            read_failed: store.read(cx).values_read_failure().read(cx).is_some(),
            casting_enabled: config.read(cx).cast_enabled,
            volume_on_receiver: cast.receiver_without_volume(cx).is_some(),
        }
    }
}

fn transport_actions<P: Playback, Q: Queue>(
    store: &Entity<PlaybackStore>,
    playback: &Arc<P>,
    queue: Arc<Q>,
    calls: &Calls,
) -> TransportActions {
    let (playing, next, previous, repeat) =
        (playback.clone(), playback.clone(), playback.clone(), playback.clone());
    let (shuffle_calls, repeat_calls) = (calls.clone(), calls.clone());
    let store = store.clone();
    TransportActions {
        on_set_playing: Rc::new(move |wanted, _, cx| {
            playing.set_playing(store.read(cx).now_playing().read(cx), wanted)
        }),
        on_next: Rc::new(move |_, _| next.next_track()),
        on_previous: Rc::new(move |_, _| previous.previous_track()),
        on_set_shuffle: Rc::new(move |on, _, cx| {
            shuffle_calls.run(queue.clone().set_shuffle(on), cx)
        }),
        on_set_repeat_mode: Rc::new(move |mode, _, cx| {
            repeat_calls.run(repeat.clone().set_repeat_mode(mode), cx)
        }),
    }
}

impl<P: Playback, C: Cast, H: ImageCore> Render for GpuiNowPlayingBarContainer<P, C, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let button = || StyleRefinement::default().flex_none().size(ThemeSize::HIT_TARGET);
        // Casting is opt-in, and while it is off core browses nothing and refuses every session,
        // so the bar has no Play on control.
        let cast = self
            .shown
            .casting_enabled
            .then(|| GpuiCastButton::new(self.cast.clone()).into_any_element());
        let volume = if self.shown.volume_on_receiver {
            self.volume.clone().into_any_element()
        } else {
            self.volume
                .clone()
                .cached(
                    StyleRefinement::default()
                        .flex_none()
                        .w(volume_controls_width())
                        .h(ThemeSize::HIT_TARGET),
                )
                .into_any_element()
        };
        let track = if self.shown.read_failed {
            self.track.clone().into_any_element()
        } else {
            self.track
                .clone()
                .cached(StyleRefinement::default().w_full().h(ThemeSize::BAR_ARTWORK))
                .into_any_element()
        };
        GpuiNowPlayingBar {
            track,
            transport: self
                .transport
                .clone()
                .cached(StyleRefinement::default().w_full().h(TRANSPORT_HEIGHT))
                .into_any_element(),
            progress: self
                .progress
                .clone()
                .cached(StyleRefinement::default().w_full().h(SEEK_HEIGHT))
                .into_any_element(),
            cast,
            queue: self.queue.clone().cached(button()).into_any_element(),
            volume,
            theme,
        }
    }
}
