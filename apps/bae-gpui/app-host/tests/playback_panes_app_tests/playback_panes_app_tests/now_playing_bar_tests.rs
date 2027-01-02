//! What the now playing bar shows, its drop, its badge and what a new playback line renders.

use std::{num::NonZeroU32, time::Duration};

use bae_gpui_app_host::{
    now_playing_window::{
        line_of_track, playing_track, BarSetup, BarWindow, ALBUMS, PLAYING_TRACK,
    },
    view_stage::{Shown, ViewStage},
};
use bae_gpui_bae_kit::{
    strings::LocalePreferences,
    text,
    theme::{GpuiTheme, GpuiWindowTheme, ThemeSpace},
    BridgeError, BridgeErrorCategory, BridgePlaybackPauseReason, BridgePlaybackValueState,
    BridgeSideHeading, BridgeSidePausePrompt, BridgeSortCriterion, BridgeSortDirection,
    BridgeSortField, BridgeTrackChoice,
};
use bae_gpui_bae_kit_services::QueueItemsAdded;
use bae_gpui_bae_kit_views::MotionSettings;
use bae_gpui_fake_core::{fake_current_track, FakeLibrary};
use bae_gpui_now_playing::GpuiQueueAddBadge;
use bae_gpui_services::drag_payload::AlbumDragPayload;
use bae_gpui_test_support::{
    logged,
    test_strings::{english, strings_in},
};
use bae_gpui_work_budgets::{
    answered_input, queue_add_badge_at_120_hz, queue_add_badge_at_60_hz, WorkBudget,
};
use gpui::{point, px, Bounds, Modifiers, MouseButton, Pixels, TestAppContext};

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

/// The queue button's badge alone, settled, with its motion on unless `motion_off`.
async fn badge(motion_off: bool) -> ViewStage<GpuiQueueAddBadge> {
    ViewStage::open(
        px(100.),
        move |_, cx| {
            let motion = MotionSettings::default();
            motion.set_fixed(motion_off, cx);
            cx.set_global(motion);
        },
        |sources, cx| {
            let strings = english().into_entity(cx);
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
    let mut stage = badge(false).await;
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
    stage.run_at(Duration::from_nanos(16_666_667), Duration::from_millis(300));
    assert_eq!(counts(&mut stage), Vec::<String>::new());
    stage.settle();
    stage.finish();
}

#[gpui::test]
async fn with_motion_off_the_badge_goes_when_its_time_is_up(_cx: &mut TestAppContext) {
    let mut stage = badge(true).await;
    add(&stage, 3);
    assert_eq!(counts(&mut stage), ["3"]);
    stage.cx.executor().advance_clock(Duration::from_millis(1_400));
    assert_eq!(counts(&mut stage), Vec::<String>::new());
    stage.settle();
    stage.finish();
}

#[gpui::test]
async fn a_screen_reader_hears_the_badge_until_it_is_on_its_way_out(_cx: &mut TestAppContext) {
    let mut stage = badge(false).await;
    stage.window.activate_accessibility();
    add(&stage, 3);
    stage.cx.run_until_parked();
    let read = stage.window.read_aria();
    let words = read.iter().filter_map(|node| node["value"].as_str().or(node["label"].as_str()));
    assert_eq!(words.collect::<Vec<_>>(), ["3"]);
    stage.cx.executor().advance_clock(Duration::from_millis(1_400));
    assert_eq!(counts(&mut stage), ["3"], "the badge is on its way out");
    assert_eq!(stage.window.read_aria(), Vec::<serde_json::Value>::new());
    stage.run_at(Duration::from_nanos(16_666_667), Duration::from_millis(300));
    stage.settle();
    stage.finish();
}

async fn one_addition(frame: Duration, budget: WorkBudget) {
    let mut stage = badge(false).await;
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
    let before = stage.shown();
    assert!(before.has(&named("Artist Name")), "{before:?}");
    let store = stage.store.clone();
    stage.window.app.counted(WorkBudget::discrete("Close the side's prompt"), move |app| {
        app.cx.update(|cx| {
            store.update(cx, |store, cx| store.dismiss_side_pause_prompt("side-a".into(), cx))
        });
    });
    let after = stage.shown();
    assert!(after.has(&named("Side A ended")), "{after:?}");
    stage.finish();
}

#[gpui::test]
async fn casting_off_in_settings_leaves_no_play_on_control(_cx: &mut TestAppContext) {
    let mut stage =
        BarWindow::open(BarSetup { casting_enabled: false, ..Default::default() }).await;
    let shown = stage.shown();
    assert!(!shown.controls.iter().any(|(name, _)| name.starts_with("Play on")), "{shown:?}");
    assert!(shown.has("Queue"), "{shown:?}");
    stage.finish();
}

#[gpui::test]
async fn the_bars_hairline_takes_no_room(_cx: &mut TestAppContext) {
    let mut stage = BarWindow::open(BarSetup::default()).await;
    let bar = stage.window.input.visual.debug_bounds("now-playing-bar").expect("the bar is drawn");
    // The play button over the position strip, between the bar's two paddings.
    let column = px(48.) + ThemeSpace::RELATED + px(20.);
    assert_eq!(bar.size.height, column + ThemeSpace::GROUP * 2.);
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
    let words = stage.shown().words;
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
async fn a_volume_the_database_cannot_store_is_shown_and_is_no_bug(_cx: &mut TestAppContext) {
    let budget = WorkBudget::discrete("Click the volume slider");
    a_failed_store_is_shown_and_is_no_bug(budget, "volume-slider-track", "set_volume").await;
}

#[gpui::test]
async fn a_mute_the_database_cannot_store_is_shown_and_is_no_bug(_cx: &mut TestAppContext) {
    let budget = WorkBudget::discrete("Click the mute button");
    a_failed_store_is_shown_and_is_no_bug(budget, "volume-mute", "set_muted").await;
}

/// Clicks `control`, whose write `call` the database could not store, and checks that the bar shows
/// the database's failure and reports no bug.
async fn a_failed_store_is_shown_and_is_no_bug(
    budget: WorkBudget,
    control: &'static str,
    call: &'static str,
) {
    let failure = BridgeError::diagnostic(BridgeErrorCategory::Database, "the disk is full");
    let mut stage = BarWindow::open(BarSetup { write: Err(failure), ..Default::default() }).await;
    let budget =
        budget.allow_draws(4, "GPUI draws the press, the release, the failure and its alert");
    let calls = stage.calls.clone();
    let input = &mut stage.window.input;
    stage.window.app.counted(budget, move |app| {
        let at = input.visual.debug_bounds(control).expect("the control").center();
        input.visual.simulate_click(at, Modifiers::none());
        app.cx.run_until_parked();
        assert_eq!(calls.arguments(call).len(), 1);
        assert!(calls.hand_on_next(), "the write owes its answer");
    });
    assert!(stage.bugs.reports().is_empty(), "{:?}", stage.bugs.reports());
    assert!(stage.window.shown_error(&stage.alert).is_some());
    stage.finish();
}

#[gpui::test]
async fn a_volume_write_ended_by_the_close_is_no_bug(_cx: &mut TestAppContext) {
    let setup = BarSetup { write: Err(BridgeError::ShuttingDown), ..Default::default() };
    let mut stage = BarWindow::open(setup).await;
    let budget = WorkBudget::discrete("Click the volume slider")
        .allow_draws(3, "GPUI draws the press, the release and the write's answer");
    let calls = stage.calls.clone();
    let input = &mut stage.window.input;
    let ((), events) = logged(|| {
        stage.window.app.counted(budget, move |app| {
            let track =
                input.visual.debug_bounds("volume-slider-track").expect("the slider").center();
            input.visual.simulate_click(track, Modifiers::none());
            app.cx.run_until_parked();
            assert!(calls.hand_on_next(), "the write of the volume owes its answer");
        });
    });
    assert!(stage.bugs.reports().is_empty(), "{:?}", stage.bugs.reports());
    assert!(stage.window.shown_error(&stage.alert).is_none());
    assert!(!events.iter().any(|event| event.starts_with("ERROR")), "{events:?}");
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
    let shown = stage.shown();
    assert!(shown.words.contains(&"Could not read what is playing.".to_owned()), "{shown:?}");
    assert!(!shown.controls.iter().any(|(name, _)| name.starts_with("Now playing")), "{shown:?}");
    assert_eq!(stage.failed_reads.borrow().len(), 1);

    let details = stage.middle_of("Details");
    let input = &mut stage.window.input;
    let budget = answered_input("playback_read_failure_details", 0);
    stage.window.app.counted(budget, move |_| {
        input.visual.simulate_click(details, Modifiers::none());
    });
    let words = stage.shown().words;
    let cause = "The row could not be read";
    assert!(words.iter().any(|words| words.replace('\u{a0}', " ").contains(cause)), "{words:?}");
    stage.window.input("Close the alert", |window| window.shortcut("escape"));
    stage.finish();
}

#[gpui::test]
async fn a_failed_read_of_the_queue_status_keeps_the_playing_track(_cx: &mut TestAppContext) {
    let mut stage = BarWindow::open(BarSetup::default()).await;
    let (queue_status, reads) = (stage.queue_status.clone(), stage.reads.clone());
    let budget = WorkBudget::discrete("A read of the queue's status fails")
        .allow_draws(0, "nothing the bar shows changes");
    stage.window.app.counted(budget, move |_| {
        queue_status.owe(Err(BridgeError::internal("The row could not be read")));
        assert!(reads.hand_on("subscribe_queue_status"));
    });
    let shown = stage.shown();
    assert!(shown.has(&format!("Now playing, Title {PLAYING_TRACK} by Artist Name")), "{shown:?}");
    assert_eq!(stage.failed_reads.borrow().len(), 1);
    stage.finish();
}

#[gpui::test]
async fn a_new_language_renames_play_on(_cx: &mut TestAppContext) {
    let mut stage = BarWindow::open(BarSetup::default()).await;
    let play_on = |shown: Shown| shown.controls.iter().any(|(name, _)| name.starts_with("Play on"));
    assert!(play_on(stage.shown()));
    let strings = stage.strings.clone();
    let german = LocalePreferences { languages: vec!["de-DE".into()], ..Default::default() };
    stage
        .window
        .app
        .cx
        .update(|cx| strings.update(cx, |strings, cx| strings.refresh(german.resolve(), cx)));
    stage.window.app.settle().expect("the window settles");
    assert!(!play_on(stage.shown()));
    stage.finish();
}

/// The bar with its playing track, after the translation changes to Hebrew.
async fn bar_in_hebrew() -> BarWindow {
    let stage =
        BarWindow::open(BarSetup { state: playing_track(PLAYING_TRACK), ..Default::default() })
            .await;
    let strings = stage.strings.clone();
    let hebrew = LocalePreferences { languages: vec!["he".into()], ..Default::default() };
    stage
        .window
        .app
        .cx
        .update(|cx| strings.update(cx, |strings, cx| strings.refresh(hebrew.resolve(), cx)));
    stage.window.app.settle().expect("the window settles");
    stage
}

/// The boxes of the Queue button named `queue` and of the number on its badge, once three
/// tracks are added.
fn queue_and_count(stage: &mut BarWindow, queue: &str) -> [Bounds<Pixels>; 2] {
    let store = stage.store.clone();
    stage.window.app.cx.update(|cx| {
        store.update(cx, |_, cx| {
            cx.emit(QueueItemsAdded(NonZeroU32::new(3).expect("an add of some")))
        })
    });
    stage.window.app.cx.run_until_parked();
    let button = stage.bounds_of(queue);
    let texts = stage.window.input.painted_texts();
    let count = texts.iter().find(|(text, _)| text == "3").expect("the badge shows the count").1;
    [button, count]
}

#[gpui::test]
async fn the_queues_badge_is_at_its_left_corner_in_hebrew(_cx: &mut TestAppContext) {
    let mut stage = bar_in_hebrew().await;
    let queue = text!(strings_in("he"), Localizable, "Queue");
    let [button, count] = queue_and_count(&mut stage, &queue);
    // The badge stands out of the corner by as much as it pads its words.
    assert_eq!(count.left(), button.left(), "{button:?} {count:?}");
    stage.finish();
}

#[gpui::test]
async fn the_queues_badge_is_at_its_right_corner_in_english(_cx: &mut TestAppContext) {
    let mut stage = BarWindow::open(BarSetup::default()).await;
    let [button, count] = queue_and_count(&mut stage, "Queue");
    assert_eq!(count.right(), button.right(), "{button:?} {count:?}");
    stage.finish();
}

#[gpui::test]
async fn the_transport_keeps_its_order_from_right_to_left(_cx: &mut TestAppContext) {
    let mut stage = bar_in_hebrew().await;
    let hebrew = strings_in("he");
    // The track plays, so the play button pauses.
    let buttons = [
        text!(hebrew, Localizable, "Shuffle"),
        text!(hebrew, Localizable, "Previous"),
        text!(hebrew, Localizable, "Pause"),
        text!(hebrew, Localizable, "Next"),
        text!(hebrew, Localizable, "Repeat"),
    ]
    .map(|name| stage.bounds_of(&name));
    assert!(buttons.windows(2).all(|pair| pair[0].right() <= pair[1].left()), "{buttons:?}");
    stage.finish();
}

#[gpui::test]
async fn the_volume_keeps_its_order_from_right_to_left(_cx: &mut TestAppContext) {
    let mut stage = bar_in_hebrew().await;
    let hebrew = strings_in("he");
    let mute = stage.bounds_of(&text!(hebrew, Localizable, "Mute"));
    let volume = stage.bounds_of(&text!(hebrew, Localizable, "Volume"));
    assert!(mute.right() <= volume.left(), "{mute:?} {volume:?}");
    for x in [volume.left() + px(2.), volume.right() - px(2.)] {
        let budget = WorkBudget::discrete("Click the volume slider")
            .allow_draws(3, "GPUI draws the press, the release and the write's answer");
        let calls = stage.calls.clone();
        let input = &mut stage.window.input;
        stage.window.app.counted(budget, move |app| {
            input.visual.simulate_click(point(x, volume.center().y), Modifiers::none());
            app.cx.run_until_parked();
            assert!(calls.hand_on_next(), "the write of the volume owes its answer");
        });
    }
    let asked: Vec<f32> = stage
        .calls
        .arguments("set_volume")
        .iter()
        .map(|volume| volume.parse().expect("a volume"))
        .collect();
    assert!(matches!(asked[..], [left, right] if left < right), "{asked:?}");
    stage.finish();
}

#[gpui::test]
async fn the_seek_bar_keeps_its_order_in_hebrew(_cx: &mut TestAppContext) {
    let mut stage = bar_in_hebrew().await;
    let [elapsed, duration] = ["seek-bar-elapsed", "seek-bar-duration"]
        .map(|id| stage.window.input.visual.debug_bounds(id).expect("the bar draws its clocks"));
    assert!(elapsed.right() <= duration.left(), "{elapsed:?} {duration:?}");
    stage.finish();
}

#[gpui::test]
async fn the_bar_puts_the_playing_track_at_the_right_in_hebrew(_cx: &mut TestAppContext) {
    let mut stage = bar_in_hebrew().await;
    let title = format!("Title {PLAYING_TRACK}");
    let texts = stage.window.input.painted_texts();
    let track = texts.iter().find(|(text, _)| *text == title).expect("the bar names the track").1;
    let volume = stage.bounds_of(&text!(strings_in("he"), Localizable, "Volume"));
    assert!(volume.right() <= track.left(), "{volume:?} {track:?}");
    stage.finish();
}
