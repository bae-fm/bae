//! The side pane over the preview's content: the queue's card over a slot for its tracks, and a
//! slot for the content of the other tabs.

use std::{rc::Rc, sync::Arc};

use bae_gpui_album_tracks::TrackSaveAs;
use bae_gpui_bae_kit::{
    diagnostics::BugReports,
    strings::HistoryWords,
    text_direction::TextDirection,
    theme::{GpuiWindowTheme, ThemeSize, ThemeSpace},
    BridgeCoverImageSource, BridgeCreditLine, BridgeCreditedName, BridgeHistoryShown,
    BridgeImageRef, BridgeLibraryImageType, BridgeNowPlayingDisplay, BridgeNowPlayingTrack,
    BridgePictureFit, BridgePlaybackPauseReason, BridgePlaybackTimeline, BridgePlaybackValueState,
    BridgePlayingTrack, BridgeQueueStatus, BridgeRepeatMode, BridgeSavePreset, BridgeTimelinePoint,
    BridgeTrackBufferedChange, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    ImageContent, ImageStore, Library, LibraryProjectionStore, PlaybackStore, PreparedLibrary,
};
use bae_gpui_bae_kit_store::{LatestStream, UnansweredCount};
use bae_gpui_bae_kit_views::control::Control;
use bae_gpui_components::GpuiInlineMenu;
use bae_gpui_fake_core::{
    fake_listed_track, FakeAlbumCommands, FakeAppHandle, FakeBridgeHost, FakeImages, FakeLibrary,
    FakeOutputs, FakeStream, OwedAnswers,
};
use bae_gpui_library_kit::{ListedTrackActions, QueueActions};
use bae_gpui_playback_panes::{
    GpuiHistoryEmpty, GpuiPlaybackQueue, GpuiQueueNowPlayingCard, GpuiSidePane,
};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert, desktop_services::DesktopServices, drag_payload::DragSession,
    outputs::Outputs, ui_store::SidePaneTab, ui_store::UiStore,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use bae_gpui_test_support::panicking_bug_reports;
use gpui::{
    div, px, AnyElement, App, AppContext, Entity, IntoElement, ParentElement, Styled, Window,
};

use crate::{
    gpui_picture_sections,
    gpui_presentations::{stack, strings},
    gpui_side_pane_header::header,
    scenes::{board_picture_bytes, component, preview, preview_slot, ComponentDraw},
};

/// The preview's sample track, 4:51 long and 1:42 in.
const TRACK: &str = "track";
const ALBUM: &str = "Low Tide Hours";
const ARTIST: &str = "Mara Quill";
const DURATION_MS: u64 = 291_000;
const ELAPSED_MS: i64 = 102_000;
/// The margin the preview's history leaves its plays' times.
const HANG: f32 = 40.;

/// What one of the preview's queue rows says plays.
#[derive(Clone, Copy)]
struct Playing {
    is_playing: bool,
    cover: bool,
    /// Whether the library still holds the track.
    held: bool,
    artist: bool,
}

const PLAYING: Playing = Playing { is_playing: true, cover: true, held: true, artist: true };

pub(super) const SCENES: [Scene<ComponentDraw>; 11] = [
    component("gpui.component.side-pane.playing", |window, cx| queue(PLAYING, window, cx)),
    component("gpui.component.side-pane.paused", |window, cx| {
        queue(Playing { is_playing: false, ..PLAYING }, window, cx)
    }),
    component("gpui.component.side-pane.no-cover", |window, cx| {
        queue(Playing { cover: false, ..PLAYING }, window, cx)
    }),
    component("gpui.component.side-pane.no-album", |window, cx| {
        queue(Playing { cover: false, held: false, ..PLAYING }, window, cx)
    }),
    component("gpui.component.side-pane.no-artist", |window, cx| {
        queue(Playing { artist: false, ..PLAYING }, window, cx)
    }),
    component("gpui.component.side-pane.empty", empty_queue),
    component("gpui.component.side-pane.playlists", |window, cx| {
        other(SidePaneTab::Playlists, false, "Playlists", window, cx)
    }),
    component("gpui.component.side-pane.playlist-open", |window, cx| {
        other(SidePaneTab::Playlists, true, "The open playlist’s page", window, cx)
    }),
    component("gpui.component.side-pane.history", |window, cx| {
        #[expect(
            clippy::disallowed_methods,
            reason = "the preview places its parts from the left, as its board does"
        )]
        let slot = div()
            .pl(ThemeSpace::RELATED + px(HANG) + ThemeSpace::GROUP)
            .pr(ThemeSpace::RELATED)
            .child(preview_slot("Listening history", cx));
        pane(SidePaneTab::History, false, slot.into_any_element(), window, cx)
    }),
    component("gpui.component.side-pane.history-empty", |window, cx| {
        empty_history(BridgeHistoryShown::Everyone, window, cx)
    }),
    component("gpui.component.side-pane.history-empty-for-a-person", |window, cx| {
        empty_history(BridgeHistoryShown::Member { name: "Ben".into() }, window, cx)
    }),
];

/// The preview's row: the pane on `tab` over `content`, in a box 600 tall.
fn pane(
    tab: SidePaneTab,
    open: bool,
    content: AnyElement,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let header = header(tab, open, window, cx);
    let theme = BaeShotLook::theme();
    let direction = TextDirection::LeftToRight;
    let pane = GpuiSidePane { header, content, direction, theme }.element(window);
    preview(div().h(px(600.)).flex().child(pane))
}

fn other(
    tab: SidePaneTab,
    open: bool,
    slot: &'static str,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let content = div().px(ThemeSpace::RELATED).child(preview_slot(slot, cx));
    pane(tab, open, content.into_any_element(), window, cx)
}

fn empty_history(shown: BridgeHistoryShown, window: &mut Window, cx: &mut App) -> AnyElement {
    let strings = strings(window, cx);
    let (title, name) = {
        let strings = strings.read(cx);
        (HistoryWords::empty_title(&shown, strings), HistoryWords::shown_name(&shown, strings))
    };
    let menu = GpuiInlineMenu {
        control: Control::new("history-choice", name, &cx.focus_handle()),
        action: true,
        entries: Rc::new(|_| Vec::new()),
        stack: stack(window, cx),
        theme: BaeShotLook::theme(),
    };
    let empty = GpuiHistoryEmpty { title: title.into(), menu }.element(BaeShotLook::theme(), cx);
    pane(SidePaneTab::History, false, empty, window, cx)
}

/// The open library's parts that the queue reads and writes through.
struct Parts {
    store: Entity<PlaybackStore>,
    actions: ListedTrackActions<FakeAppHandle, FakeOutputs, FakeAlbumCommands>,
    queue: Rc<QueueActions<FakeAppHandle>>,
    images: ImageStore<FakeImages>,
}

fn parts(cover: bool, window: &mut Window, cx: &mut App) -> Parts {
    let line = OwedAnswers::default();
    let fake = FakeLibrary::new("side-pane");
    let preset: BridgeSavePreset =
        fake.seed.as_ref().expect("a new fake has a seed").saving.last_save_preset.clone();
    let host = FakeBridgeHost::empty_device();
    let handle = host.prepared(Arc::new(fake)).open(false).expect("the fake library opens");
    let theme = GpuiWindowTheme::fixed(BaeShotLook::theme(), cx);
    let strings = cx.new(|_| BaeShotLook::strings());
    let unanswered = UnansweredCount::default();
    // The buffered feed has its own line: the card's strip buffers nothing.
    let (buffered, _feed) = LatestStream::track_buffered(
        FakeStream::<BridgeTrackBufferedChange>::new(
            &OwedAnswers::default(),
            "feed_track_buffered",
        ),
        |error, _| panic!("the buffered feed failed ({error})"),
        cx,
    );
    let store = cx.new(|cx| {
        PlaybackStore::new(
            buffered,
            unanswered.clone(),
            |error| panic!("an upcoming read did not close ({error})"),
            cx,
        )
    });
    let fake_images = Arc::new(FakeImages::new(line.clone()));
    if cover {
        let content = ImageContent::from(BridgeCoverImageSource::Library { image: cover_image() });
        let side = ThemeSize::BAR_ARTWORK.into();
        let pixels = ImageStore::<FakeImages>::pixel_width(side, window.scale_factor());
        fake_images.answer_image(
            &content,
            pixels,
            BridgePictureFit::Cover,
            Ok(Some(board_picture_bytes(ALBUM))),
        );
    }
    let images = ImageStore::new(fake_images, cx.background_executor().clone());
    gpui_picture_sections::stage(line, images.clone(), cx);
    let alert = cx.new(AppErrorAlert::new);
    let ui = cx.new(|cx| UiStore::new(alert, cx));
    let projections = cx.new(|cx| {
        LibraryProjectionStore::new(
            unanswered.clone(),
            Rc::new(BaeShotLook::strings()),
            panicking_bug_reports(),
            |error| panic!("{error}"),
            cx,
        )
    });
    let calls = handle.outputs();
    let save_as = TrackSaveAs {
        export: handle.export(),
        outputs: cx.new(|_| Outputs::new(calls, panicking_bug_reports())),
        last_save_preset: cx.new(|_| preset),
        open_formats: Rc::new(|_, _| unreachable!("a shot opens no sheet")),
        formats_failed: Rc::new(|_, _| unreachable!("a shot opens no sheet")),
        choose_file: Rc::new(|_, _, _, _, _| None),
        stack: stack(window, cx),
        theme,
        strings: strings.clone(),
    };
    let library =
        Rc::new(Library::new(handle, BugReports::new(Arc::new(RecordingBugReporter::default()))));
    let drags = Rc::new(DragSession::default());
    let actions = ListedTrackActions::new(
        library.clone(),
        ui.clone(),
        projections,
        store.clone(),
        save_as,
        LatestStream::default(),
        drags.clone(),
        unanswered.clone(),
        Rc::new(|error| panic!("{error}")),
        cx,
    );
    let queue = Rc::new(QueueActions::new(library, ui, strings, store.clone(), drags, unanswered));
    Parts { store, actions, queue, images }
}

/// The actions of the queue's library, which a preview's track rows act through.
pub(super) fn listed_actions(
    window: &mut Window,
    cx: &mut App,
) -> ListedTrackActions<FakeAppHandle, FakeOutputs, FakeAlbumCommands> {
    parts(false, window, cx).actions
}

fn cover_image() -> BridgeImageRef {
    BridgeImageRef {
        id: "cover".into(),
        version: "1".into(),
        image_type: BridgeLibraryImageType::Cover,
    }
}

/// Give `store` the track the row plays.
fn play(store: &Entity<PlaybackStore>, row: Playing, cx: &mut App) {
    let display = if row.held {
        let mut listed = fake_listed_track(TRACK);
        listed.display.title = ALBUM.into();
        listed.display.artist_line = row.artist.then(|| BridgeCreditLine {
            names: vec![BridgeCreditedName { name: ARTIST.into(), join: None, link: None }],
        });
        listed.display.cover_image = row.cover.then(cover_image);
        BridgeNowPlayingDisplay::Library { track: listed }
    } else {
        BridgeNowPlayingDisplay::Removed
    };
    let track = BridgeNowPlayingTrack {
        track: BridgePlayingTrack { track_id: TRACK.into(), duration_ms: Some(DURATION_MS) },
        display,
    };
    let state = if row.is_playing {
        BridgePlaybackValueState::Playing { track }
    } else {
        BridgePlaybackValueState::Paused { track, reason: BridgePlaybackPauseReason::Manual }
    };
    store.update(cx, |store, cx| {
        store.apply(state, cx);
        store.apply_timeline(
            BridgePlaybackTimeline {
                library: Some(BridgeTimelinePoint {
                    track_id: TRACK.into(),
                    position_ms: ELAPSED_MS,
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

type Card = GpuiQueueNowPlayingCard<FakeAppHandle, FakeOutputs, FakeAlbumCommands, FakeImages>;

fn queue(row: Playing, window: &mut Window, cx: &mut App) -> AnyElement {
    let card: Entity<Entity<Card>> = window.use_keyed_state("side-pane-card", cx, |window, cx| {
        let Parts { store, actions, images, .. } = parts(row.cover, window, cx);
        play(&store, row, cx);
        cx.new(|cx| {
            Card::new(
                &store,
                actions,
                images,
                Rc::new(|| 0),
                Rc::new(|bug| panic!("{bug}")),
                Rc::new(|_, _| {}),
                cx,
            )
        })
    });
    let card = card.read(cx).clone();
    let slot = div().px(ThemeSpace::RELATED).child(preview_slot("Queued tracks", cx));
    let content = div().size_full().flex().flex_col().child(card).child(slot);
    pane(SidePaneTab::Queue, false, content.into_any_element(), window, cx)
}

type Queue = GpuiPlaybackQueue<FakeAppHandle, FakeOutputs, FakeAlbumCommands, FakeImages>;

fn empty_queue(window: &mut Window, cx: &mut App) -> AnyElement {
    let queue: Entity<Entity<Queue>> =
        window.use_keyed_state("side-pane-queue", cx, |window, cx| {
            let Parts { store, actions, queue, images } = parts(false, window, cx);
            store.update(cx, |store, cx| {
                store.apply_queue_status(
                    BridgeQueueStatus {
                        context: None,
                        shuffled: false,
                        repeat_mode: BridgeRepeatMode::Off,
                        has_next: false,
                        has_previous: false,
                        is_empty: true,
                    },
                    cx,
                );
            });
            cx.new(|cx| {
                Queue::new(
                    &store,
                    actions,
                    queue,
                    images,
                    Rc::new(|| 0),
                    Rc::new(|bug| panic!("{bug}")),
                    Rc::new(|_, _| {}),
                    cx,
                )
            })
        });
    let queue = queue.read(cx).clone();
    pane(SidePaneTab::Queue, false, queue.into_any_element(), window, cx)
}
