//! What the now playing bar shows, its drop, its badge and what a new playback line renders.

use std::{num::NonZeroU32, time::Duration};

use bae_gpui_app_host::{
    now_playing_window::{
        line_of_track, playing_track, BarSetup, BarWindow, ALBUMS, PLAYING_TRACK,
    },
    test_strings::english,
    view_stage::ViewStage,
};
use bae_gpui_bae_kit::{
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeError, BridgePlaybackPauseReason, BridgePlaybackValueState, BridgeSideHeading,
    BridgeSidePausePrompt, BridgeSortCriterion, BridgeSortDirection, BridgeSortField,
    BridgeTrackChoice,
};
use bae_gpui_bae_kit_services::QueueItemsAdded;
use bae_gpui_bae_kit_views::MotionSettings;
use bae_gpui_fake_core::{fake_current_track, FakeLibrary};
use bae_gpui_now_playing::GpuiQueueAddBadge;
use bae_gpui_services::drag_payload::AlbumDragPayload;
use bae_gpui_work_budgets::{queue_add_badge_at_120_hz, queue_add_badge_at_60_hz, WorkBudget};
use gpui::{px, AppContext, Modifiers, MouseButton, TestAppContext};

/// The tracks of the dropped albums, in the order core reads them.
const ORDERED: [&str; 3] = ["track-7", "track-8", "track-9"];

#[gpui::test]
async fn albums_picked_in_reverse_drop_in_the_librarys_order(_cx: &mut TestAppContext) {
    fn answering(library: &mut FakeLibrary) {
        library.tracks_of_choices = Some(Ok(ORDERED.map(str::to_owned).to_vec()));
        library.queue_add = Some(Ok(NonZeroU32::new(3)));
    }
    let mut stage = BarWindow::open(BarSetup { library: answering, ..Default::default() }).await;
    let albums = vec!["album-2".to_owned(), "album-1".to_owned()];
    let sort = vec![BridgeSortCriterion {
        field: BridgeSortField::DateAdded,
        direction: BridgeSortDirection::Descending,
    }];
    let drag = AlbumDragPayload::new(&stage.drags, albums.clone(), sort.clone(), false)
        .expect("the drag has albums");
    stage.show_albums(drag);

    let budget = WorkBudget::discrete("Drop albums on the queue button")
        .allow_draws(5, "GPUI draws the press, the drag, the drop and each answer");
    stage.window.counted(budget, |window| {
        let from = window.visual.debug_bounds(ALBUMS).expect("the albums are drawn").center();
        let queue = window.visual.debug_bounds("queue").expect("the queue button").center();
        let none = Modifiers::none();
        window.visual.simulate_mouse_down(from, MouseButton::Left, none);
        window.visual.simulate_mouse_move(queue, MouseButton::Left, none);
        window.visual.simulate_mouse_up(queue, MouseButton::Left, none);
    });

    let choices = vec![BridgeTrackChoice::Albums { album_ids: albums }];
    assert_eq!(
        stage.window.calls("track_ids_of_choices"),
        [format!("{choices:?}, {sort:?}, false")]
    );
    assert_eq!(stage.window.calls("add_to_queue"), [format!("{ORDERED:?}")]);
    stage.finish();
}

#[gpui::test]
async fn a_new_playback_line_renders_no_part_of_the_bar_but_the_seek_bar(_cx: &mut TestAppContext) {
    let mut stage =
        BarWindow::open(BarSetup { state: playing_track(PLAYING_TRACK), ..Default::default() })
            .await;
    let (timeline, reads) = (stage.timeline.clone(), stage.reads.clone());

    let work = stage.window.app.counted(WorkBudget::discrete("A new playback line"), move |_| {
        timeline.owe(Ok(line_of_track(PLAYING_TRACK, 60_000, 0)));
        assert!(reads.hand_on("subscribe_playback_timeline"));
    });

    // The window renders the seek bar with its clocks, and what holds it: the host with its
    // presentations and the bar's layout. No other part of the bar renders.
    let rendered: Vec<&str> = work
        .values()
        .flat_map(|window| window.renders.keys())
        .map(|name| name.split('<').next().expect("a type name"))
        .map(|name| name.rsplit("::").next().expect("a type name"))
        .collect();
    assert_eq!(
        rendered,
        [
            "BarHost",
            "Presentations",
            "TickingLabel",
            "GpuiSeekBar",
            "GpuiSlimTrack",
            "GpuiNowPlayingBarContainer",
            "GpuiPlaybackProgress",
        ],
        "{work:#?}"
    );
    stage.finish();
}

/// The queue button's badge alone, settled, with its motion on.
async fn badge() -> ViewStage<GpuiQueueAddBadge> {
    ViewStage::open(
        px(100.),
        |_, cx| cx.set_global(MotionSettings::default().child(Some(false))),
        |sources, cx| {
            let strings = cx.new(|_| english());
            let theme = GpuiTheme::resolve(Default::default(), gpui::WindowAppearance::Dark);
            let theme = GpuiWindowTheme::fixed(theme, cx);
            GpuiQueueAddBadge::new(&sources.store, strings, theme, cx)
        },
    )
    .await
}

fn add(stage: &ViewStage<GpuiQueueAddBadge>, count: u32) {
    let store = stage.sources.store.clone();
    stage.cx.update(|cx| {
        store.update(cx, |_, cx| {
            cx.emit(QueueItemsAdded(NonZeroU32::new(count).expect("an add of some")))
        })
    });
}

/// The counts the window paints now.
fn counts(stage: &mut ViewStage<GpuiQueueAddBadge>) -> Vec<String> {
    stage.cx.run_until_parked();
    stage.window.painted_words()
}

#[gpui::test]
async fn the_badge_starts_again_on_a_new_number_and_goes_after_the_last(_cx: &mut TestAppContext) {
    let mut stage = badge().await;
    add(&stage, 3);
    assert_eq!(counts(&mut stage), ["3"]);
    stage.cx.executor().advance_clock(Duration::from_millis(1_000));
    add(&stage, 2);
    assert_eq!(counts(&mut stage), ["2"]);
    // The first number's time has passed, and the second's has not.
    stage.cx.executor().advance_clock(Duration::from_millis(1_000));
    assert_eq!(counts(&mut stage), ["2"]);
    stage.cx.executor().advance_clock(Duration::from_millis(400));
    assert_eq!(counts(&mut stage), ["2"], "the badge is on its way out");
    stage.cx.executor().advance_clock(Duration::from_millis(200));
    assert_eq!(counts(&mut stage), Vec::<String>::new());
    stage.settle();
    stage.finish();
}

async fn one_addition(frame: Duration, budget: WorkBudget) {
    let mut stage = badge().await;
    add(&stage, 3);
    stage.run_at(frame, Duration::from_secs(2));
    stage.check(budget);
    stage.run_at(frame, Duration::from_secs(1));
    assert_eq!(stage.drawn(), 0, "a badge that has gone draws nothing");
    assert_eq!(counts(&mut stage), Vec::<String>::new());
    stage.finish();
}

#[gpui::test]
async fn one_addition_at_60_hz(_cx: &mut TestAppContext) {
    one_addition(Duration::from_nanos(16_666_667), queue_add_badge_at_60_hz()).await;
}

#[gpui::test]
async fn one_addition_at_120_hz(_cx: &mut TestAppContext) {
    one_addition(Duration::from_nanos(8_333_333), queue_add_badge_at_120_hz()).await;
}

/// The words the window paints.
fn words(stage: &mut BarWindow) -> Vec<String> {
    stage.input().painted_words()
}

/// The names of the controls the window paints.
fn controls(stage: &mut BarWindow) -> Vec<String> {
    let painted = stage.input().painted_semantics();
    painted.into_iter().filter_map(|(semantics, _)| semantics.label).collect()
}

#[gpui::test]
async fn an_ended_side_shows_the_artist_until_its_prompt_closes(_cx: &mut TestAppContext) {
    let side_ended = BridgePlaybackValueState::Paused {
        track: fake_current_track(PLAYING_TRACK),
        reason: BridgePlaybackPauseReason::SideEnded {
            prompt: BridgeSidePausePrompt {
                id: "side-a".into(),
                ended: BridgeSideHeading::Sided { side_letter: "A".into() },
                countdown: None,
            },
        },
    };
    let mut stage = BarWindow::open(BarSetup { state: side_ended, ..Default::default() }).await;
    let named = |line: &str| format!("Now playing, Title {PLAYING_TRACK} by {line}");
    let before = controls(&mut stage);
    assert!(before.contains(&named("Artist Name")), "{before:?}");
    let store = stage.store.clone();
    stage.window.app.counted(WorkBudget::discrete("Close the side's prompt"), move |app| {
        app.cx.update(|cx| {
            store.update(cx, |store, cx| store.dismiss_side_pause_prompt("side-a".into(), cx))
        });
    });
    let after = controls(&mut stage);
    assert!(after.contains(&named("Side A ended")), "{after:?}");
    stage.finish();
}

#[gpui::test]
async fn casting_off_in_settings_leaves_no_play_on_control(_cx: &mut TestAppContext) {
    let mut stage =
        BarWindow::open(BarSetup { casting_enabled: false, ..Default::default() }).await;
    let controls = controls(&mut stage);
    assert!(!controls.iter().any(|name| name.starts_with("Play on")), "{controls:?}");
    assert!(controls.iter().any(|name| name == "Queue"), "{controls:?}");
    stage.finish();
}

#[gpui::test]
async fn a_right_click_opens_the_playing_tracks_menu(_cx: &mut TestAppContext) {
    let mut stage = BarWindow::open(BarSetup::default()).await;
    let budget = WorkBudget::discrete("Right click the playing track")
        .allow_draws(3, "GPUI draws the press, the release and the menu");
    stage.window.counted(budget, |window| {
        let track = window.visual.debug_bounds("now-playing-track").expect("the button").center();
        window.visual.simulate_mouse_down(track, MouseButton::Right, Modifiers::none());
        window.visual.simulate_mouse_up(track, MouseButton::Right, Modifiers::none());
    });
    let words = words(&mut stage);
    assert!(words.contains(&"Add to queue".to_owned()), "{words:?}");
    assert!(!words.contains(&"Play".to_owned()), "{words:?}");
    assert!(!words.contains(&"Remove from queue".to_owned()), "{words:?}");
    // Closing the menu ends the reads of its playlists.
    stage.window.input("Close the menu", |window| window.shortcut("escape"));
    stage.finish();
}

#[gpui::test]
async fn a_failed_volume_write_is_reported_and_shown(_cx: &mut TestAppContext) {
    let failure = BridgeError::internal("The store is full");
    let mut stage = BarWindow::open(BarSetup { write: Err(failure), ..Default::default() }).await;
    let budget = WorkBudget::discrete("Click the volume slider")
        .allow_draws(4, "GPUI draws the press, the release, the failure and its alert");
    let calls = stage.calls.clone();
    let input = &mut stage.window.input;
    stage.window.app.counted(budget, move |app| {
        let track = input.visual.debug_bounds("volume-slider-track").expect("the slider").center();
        input.visual.simulate_click(track, Modifiers::none());
        app.cx.run_until_parked();
        assert!(calls.hand_on_next(), "the write of the volume owes its answer");
    });
    let operations: Vec<String> =
        stage.bugs.reports().into_iter().map(|(operation, _)| operation).collect();
    assert_eq!(operations, ["set the volume"]);
    assert!(stage.window.shown_error(&stage.alert).is_some());
    stage.finish();
}

#[gpui::test]
async fn a_failed_read_of_playback_shows_in_the_tracks_place(_cx: &mut TestAppContext) {
    let mut stage = BarWindow::open(BarSetup::default()).await;
    let (values, reads) = (stage.values.clone(), stage.reads.clone());
    stage.window.app.counted(WorkBudget::discrete("A read of playback fails"), move |_| {
        values.owe(Err(BridgeError::internal("The row could not be read")));
        assert!(reads.hand_on("subscribe_playback_values"));
    });
    let words = words(&mut stage);
    assert!(words.contains(&"Could not read what is playing.".to_owned()), "{words:?}");
    let controls = controls(&mut stage);
    assert!(!controls.iter().any(|name| name.starts_with("Now playing")), "{controls:?}");
    assert_eq!(stage.failed_reads.borrow().len(), 1);
    stage.finish();
}
