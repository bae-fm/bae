use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports,
    theme::{GpuiWindowTheme, ThemeSize},
    BridgeCastReceiver, BridgeConfig, BridgeCoverImageSource, BridgeCreditLine, BridgeCreditedName,
    BridgeError, BridgeImageRef, BridgeLibraryImageType, BridgeLoadingTrack,
    BridgeNowPlayingDisplay, BridgeNowPlayingTrack, BridgePictureFit, BridgePlaybackTimeline,
    BridgePlaybackValueState, BridgePlayingTrack, BridgeQueueStatus, BridgeRemotePlayback,
    BridgeRendererKind, BridgeRepeatMode, BridgeTimelinePoint, BridgeTrackBuffered,
    BridgeTrackBufferedChange, BridgeTrackSpan, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{CastStart, CastStore, ImageContent, ImageStore, PlaybackStore};
use bae_gpui_bae_kit_store::{LatestStream, UnansweredCount};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_fake_core::{
    fake_config, fake_listed_track, FakeCast, FakeImages, FakePlayback, FakeQueue, FakeStream,
    OwedAnswers,
};
use bae_gpui_now_playing::{CastControls, GpuiNowPlayingBarContainer};
use bae_gpui_services::{app_error_alert::AppErrorAlert, ui_store::UiStore};
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use bae_gpui_test_support::Settling;
use gpui::{
    div, px, AnyElement, AnyWindowHandle, App, AppContext, Entity, Global, HeadlessAppContext,
    ParentElement, Styled, Window,
};

use crate::scenes::{board_picture_bytes, component, preview, ComponentDraw};

/// The preview's sample track, 5:03 long.
const TRACK: &str = "track";
const ALBUM: &str = "Low Tide Hours";
const ARTIST: &str = "Mara Quill";
const DURATION_MS: u64 = 303_000;

/// What one of the preview's rows passes the bar.
#[derive(Clone, Copy)]
pub(super) struct Row {
    /// Whether a track is playing.
    pub track: bool,
    pub waiting: bool,
    pub held: f64,
    pub elapsed_ms: i64,
    pub cover: bool,
    /// The receiver playback is on, and whether it takes a volume.
    pub receiver: Option<(&'static str, bool)>,
    pub queue_open: bool,
    /// Whether the read of playback failed.
    pub read_failed: bool,
}

pub(super) const PLAYING: Row = Row {
    track: true,
    waiting: false,
    held: 0.6,
    elapsed_ms: 102_000,
    cover: true,
    receiver: None,
    queue_open: false,
    read_failed: false,
};

pub(super) const SCENES: [Scene<ComponentDraw>; 8] = [
    component("gpui.component.now-playing-bar.playing", |window, cx| bar(PLAYING, window, cx)),
    component("gpui.component.now-playing-bar.waiting-on-the-cloud", |window, cx| {
        bar(Row { waiting: true, held: 0.04, elapsed_ms: 5_000, ..PLAYING }, window, cx)
    }),
    component("gpui.component.now-playing-bar.nothing-played", |window, cx| {
        bar(Row { track: false, ..PLAYING }, window, cx)
    }),
    component("gpui.component.now-playing-bar.no-cover", |window, cx| {
        bar(Row { cover: false, ..PLAYING }, window, cx)
    }),
    component("gpui.component.now-playing-bar.casting", |window, cx| {
        bar(Row { receiver: Some(("Living Room", true)), ..PLAYING }, window, cx)
    }),
    component("gpui.component.now-playing-bar.no-volume", |window, cx| {
        bar(Row { receiver: Some(("Living Room", false)), ..PLAYING }, window, cx)
    }),
    component("gpui.component.now-playing-bar.queue-open", |window, cx| {
        bar(Row { queue_open: true, ..PLAYING }, window, cx)
    }),
    component("gpui.component.now-playing-bar.read-failed", |window, cx| {
        bar(Row { read_failed: true, ..PLAYING }, window, cx)
    }),
];

pub(super) type Bar = GpuiNowPlayingBarContainer<FakePlayback, FakeCast, FakeImages>;

/// The fake that answers for the bar's cover and held parts.
#[derive(Clone)]
struct Staged {
    line: OwedAnswers,
    images: ImageStore<FakeImages>,
}

impl Global for Staged {}

/// Hand the bar its cover and its held parts, then settle as any component.
pub(super) fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> gpui::Result<()> {
    cx.run_until_parked();
    let staged = cx.update(|cx| cx.global::<Staged>().clone());
    let settling = cx.update(|cx| Settling::install(cx, staged.line.clone()));
    settling
        .wait_for_shot(cx, None, |_| staged.images.unanswered_images())
        .map_err(std::io::Error::other)?;
    component_settle(cx, window)
}

fn bar(row: Row, window: &mut Window, cx: &mut App) -> AnyElement {
    let bar = view(row, window, cx);
    preview(div().w(px(1100.)).child(bar))
}

/// The playback bar that says `row`, which [`settle`] hands its cover and held parts.
pub(super) fn view(row: Row, window: &mut Window, cx: &mut App) -> Entity<Bar> {
    let shown = window.use_keyed_state("now-playing-bar", cx, |window, cx| build(row, window, cx));
    shown.read(cx).0.clone()
}

/// The bar over stores that say `row`, and what keeps its buffered feed running.
fn build(
    row: Row,
    window: &mut Window,
    cx: &mut App,
) -> (Entity<Bar>, bae_gpui_bae_kit_store::LatestFeed<BridgeTrackBuffered>) {
    let look = BaeShotLook::COMPONENT;
    let theme = GpuiWindowTheme::fixed(look.theme(), cx);
    let strings = cx.new(|_| look.strings());
    let line = OwedAnswers::default();
    let buffered = FakeStream::<BridgeTrackBufferedChange>::new(&line, "feed_track_buffered");
    let (track_buffered, feed) = LatestStream::track_buffered(
        buffered.clone(),
        |error, _| panic!("the buffered feed failed ({error})"),
        cx,
    );
    let unanswered = UnansweredCount::default();
    let store = cx.new(|cx| {
        PlaybackStore::new(
            track_buffered,
            unanswered.clone(),
            |error| panic!("the upcoming list did not close ({error})"),
            cx,
        )
    });
    let cover = BridgeImageRef {
        id: "cover".into(),
        version: "1".into(),
        image_type: BridgeLibraryImageType::Cover,
    };
    let fake = Arc::new(FakeImages::new(line.clone()));
    let pixels =
        ImageStore::<FakeImages>::pixel_width(ThemeSize::BAR_ARTWORK.into(), window.scale_factor());
    if row.track && row.cover {
        let content = ImageContent::from(BridgeCoverImageSource::Library { image: cover.clone() });
        fake.answer_image(
            &content,
            pixels,
            BridgePictureFit::Cover,
            Ok(Some(board_picture_bytes(ALBUM))),
        );
    }
    let images = ImageStore::new(fake, cx.background_executor().clone());
    cx.set_global(Staged { line: line.clone(), images: images.clone() });
    let cast_store = CastStore::new(cx);
    store.update(cx, |store, cx| {
        store.apply_level(0.7, false, cx);
        store.apply_queue_status(
            BridgeQueueStatus {
                context: None,
                shuffled: false,
                repeat_mode: BridgeRepeatMode::Off,
                has_next: row.track,
                has_previous: row.track,
                up_next_count: 0,
                is_empty: true,
            },
            cx,
        );
    });
    if row.track {
        buffered.owe(Ok(vec![BridgeTrackBufferedChange {
            key: TRACK.into(),
            value: Some(BridgeTrackBuffered {
                ranges: vec![BridgeTrackSpan { start: 0., end: row.held }],
            }),
        }]));
        let mut listed = fake_listed_track(TRACK);
        listed.display.title = ALBUM.into();
        listed.display.artist_line = Some(BridgeCreditLine {
            names: vec![BridgeCreditedName { name: ARTIST.into(), join: None, link: None }],
        });
        listed.display.cover_image = row.cover.then_some(cover);
        let track = BridgeNowPlayingTrack {
            track: BridgePlayingTrack { track_id: TRACK.into(), duration_ms: Some(DURATION_MS) },
            display: BridgeNowPlayingDisplay::Library { track: listed },
        };
        let state = if row.waiting {
            BridgePlaybackValueState::Loading {
                track: BridgeLoadingTrack::Prepared { track },
                waits_on_storage: true,
            }
        } else {
            BridgePlaybackValueState::Playing { track }
        };
        store.update(cx, |store, cx| {
            store.apply(state, cx);
            store.apply_timeline(
                BridgePlaybackTimeline {
                    library: Some(BridgeTimelinePoint {
                        track_id: TRACK.into(),
                        position_ms: row.elapsed_ms,
                        duration_ms: Some(DURATION_MS),
                        moving: false,
                        at_ms: 0,
                        seeks: 0,
                    }),
                    preview: None,
                },
                cx,
            );
        });
    }
    if row.read_failed {
        let error = BridgeError::internal("The row could not be read");
        store.update(cx, |store, cx| store.fail_values_read(error, cx));
    }
    if let Some((name, takes_volume)) = row.receiver {
        cast_store.apply_status(
            BridgeRemotePlayback::On {
                device: BridgeCastReceiver {
                    id: name.into(),
                    name: name.into(),
                    kind: BridgeRendererKind::Dlna,
                    model: None,
                    address: "192.0.2.1".into(),
                    takes_volume,
                },
            },
            cx,
        );
    }
    let alert = cx.new(AppErrorAlert::new);
    let ui = cx.new(|cx| UiStore::new(alert, cx));
    ui.update(cx, |ui, cx| ui.set_side_pane_presented(row.queue_open, cx));
    let root = cx.focus_handle();
    let stack =
        cx.new(|cx| Presentations::new(root, theme.clone(), strings.clone(), true, window, cx));
    let cast = Arc::new(FakeCast::default());
    let start =
        cx.new(|_| CastStart::new(cast.clone(), unanswered.clone(), |error, _| panic!("{error}")));
    let config = cx.new(|_| BridgeConfig { cast_enabled: true, ..fake_config("library") });
    let cast_controls = CastControls::new(
        cast,
        cast_store.clone(),
        start,
        stack.clone(),
        theme.clone(),
        strings.clone(),
    );
    let bar = cx.new(|cx| {
        Bar::new(
            store,
            config,
            ui,
            stack,
            cast_store,
            cast_controls,
            images,
            Arc::new(FakePlayback::default()),
            Arc::new(FakeQueue::default()),
            unanswered,
            BugReports::new(Arc::new(RecordingBugReporter::default())),
            Rc::new(|view, _, _, _| view),
            Rc::new(|_, _, _| {}),
            Rc::new(|| 0),
            strings,
            theme,
            window,
            cx,
        )
    });
    (bar, feed)
}
