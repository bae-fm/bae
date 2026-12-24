//! The queue's card of the playing track, and the line of an empty queue.

use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::{
    theme::{ThemeSize, ThemeSpace},
    BridgeCreditLine, BridgeNowPlayingDisplay, BridgePlaybackPauseReason, BridgePlaybackTimeline,
    BridgePlaybackValueState, BridgeTimelinePoint,
};
use bae_gpui_fake_core::fake_current_track;
use bae_gpui_services::now_playing_navigation_action::NowPlayingNavigationAction;
use bae_gpui_work_budgets::{answered_input, WorkBudget};
use gpui::{px, AppContext, Modifiers, MouseButton, TestAppContext};

use super::queue_window::{entries, playing, renders, QueueWindow};
use crate::test_strings::english;

/// Press the card's button `label` and take core's `answer`, holding the draws
/// to the budget of `interaction`, which core answers with `answers` values.
fn press_counted(
    queue: &mut QueueWindow,
    label: &str,
    interaction: &'static str,
    answer: Option<BridgePlaybackValueState>,
) {
    let at = queue.button(label).expect("the button shows");
    queue.counted(
        answered_input(interaction, usize::from(answer.is_some())),
        |window| window.visual.simulate_click(at, Modifiers::none()),
        |store, cx| {
            if let Some(state) = answer {
                store.apply(state, cx);
            }
        },
    );
}

/// The paused state of a track titled `title`.
fn paused(title: &str) -> BridgePlaybackValueState {
    let BridgePlaybackValueState::Playing { track } = playing(title) else {
        unreachable!("a playing state")
    };
    BridgePlaybackValueState::Paused { track, reason: BridgePlaybackPauseReason::Manual }
}

#[gpui::test]
async fn the_card_names_the_track_and_goes_to_it(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(Vec::new(), None).await;
    queue.plays("Current song");
    let words = queue.words();
    assert!(words.contains(&"Current song".into()), "{words:?}");
    assert!(words.contains(&"Artist Name".into()), "{words:?}");
    assert!(words.contains(&"No tracks in the queue".into()), "{words:?}");
    press_counted(&mut queue, "Go to now playing", "go_to_now_playing", None);
    assert_eq!(queue.went.get(), 1);
    queue.finish();
}

#[gpui::test]
async fn the_cards_pause_pauses_and_goes_nowhere(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(Vec::new(), None).await;
    queue.plays("Current song");
    press_counted(&mut queue, "Pause", "pause_from_queue_card", Some(paused("Current song")));
    assert_eq!(queue.window.calls("pause").len(), 1);
    assert!(queue.button("Play").is_some());
    assert_eq!(queue.went.get(), 0);
    queue.finish();
}

#[gpui::test]
async fn the_cards_play_resumes_and_goes_nowhere(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(Vec::new(), None).await;
    queue.reports(paused("Current song"));
    press_counted(&mut queue, "Play", "resume_from_queue_card", Some(playing("Current song")));
    assert_eq!(queue.window.calls("resume").len(), 1);
    assert!(queue.button("Pause").is_some());
    let words = queue.words();
    assert!(words.contains(&"Current song".into()), "{words:?}");
    assert_eq!(queue.went.get(), 0);
    queue.finish();
}

/// The queue whose card shows the playing track, with `artist_line` as its
/// credit.
async fn card_of(artist_line: impl FnOnce(&mut BridgeCreditLine)) -> QueueWindow {
    let mut queue = QueueWindow::open(Vec::new(), None).await;
    let mut state = playing("Current song");
    if let BridgePlaybackValueState::Playing { track } = &mut state {
        if let BridgeNowPlayingDisplay::Library { track } = &mut track.display {
            artist_line(&mut track.display.artist_line);
        }
    }
    let store = queue.store.clone();
    queue.window.app.cx.update(|cx| store.update(cx, |store, cx| store.apply(state, cx)));
    queue.settle();
    queue
}

#[gpui::test]
async fn a_card_with_an_artist_line_ends_under_its_strip(_cx: &mut TestAppContext) {
    let mut queue = card_of(|_| {}).await;
    // The words are the taller column, so the card's padding is all the space
    // under its strip, which is 10 points tall around its bar.
    let card = queue.painted("Go to now playing");
    let bar = queue.painted("Playback position");
    let under = card.bottom() - (bar.center().y + px(5.));
    assert!((under - ThemeSpace::GROUP).abs() < px(1.), "{under:?}");
    queue.finish();
}

#[gpui::test]
async fn a_card_without_an_artist_line_is_as_tall_as_its_cover(_cx: &mut TestAppContext) {
    let mut queue = card_of(|line| line.names.clear()).await;
    let card = queue.painted("Go to now playing");
    let tall = ThemeSize::BAR_ARTWORK + ThemeSpace::GROUP * 2.;
    assert!((card.size.height - tall).abs() < px(1.), "{:?}", card.size.height);
    queue.finish();
}

#[gpui::test]
async fn a_right_click_on_the_card_opens_the_tracks_menu(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(Vec::new(), None).await;
    queue.plays("Current song");
    let at = queue.button("Go to now playing").expect("the card shows");
    let visual = &mut queue.window.input.visual;
    visual.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    visual.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    queue.settle();
    let words = queue.words();
    assert!(words.contains(&"Play next".into()), "{words:?}");
    assert_eq!(queue.went.get(), 0);
    queue.window.input.shortcut("escape");
    queue.settle();
    queue.finish();
}

#[gpui::test]
async fn a_removed_track_has_nowhere_to_go(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(Vec::new(), None).await;
    let mut track = fake_current_track("playing");
    track.display = BridgeNowPlayingDisplay::Removed;
    let store = queue.store.clone();
    queue.window.app.cx.update(|cx| {
        store.update(cx, |store, cx| store.apply(BridgePlaybackValueState::Playing { track }, cx))
    });
    queue.settle();
    queue.press("Go to now playing");
    assert_eq!(queue.went.get(), 0);
    queue.finish();
}

/// Core's value that removes the playing track can arrive after the card drew its button
/// enabled and before the person presses it.
#[gpui::test]
async fn going_to_a_removed_track_says_something_went_wrong(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(Vec::new(), None).await;
    let mut track = fake_current_track("playing");
    track.display = BridgeNowPlayingDisplay::Removed;
    let (store, ui) = (queue.store.clone(), queue.ui.clone());
    let reported = Rc::new(RefCell::new(Vec::new()));
    let reports = reported.clone();
    queue.window.input.visual.update(|window, cx| {
        store.update(cx, |store, cx| store.apply(BridgePlaybackValueState::Playing { track }, cx));
        let strings = cx.new(|_| english());
        let report = Rc::new(move |bug: &str| reports.borrow_mut().push(bug.to_owned()));
        NowPlayingNavigationAction::new(store.clone(), ui.clone(), strings, report)
            .perform(window, cx);
    });
    queue.settle();

    assert_eq!(*reported.borrow(), ["Go to Now Playing ran with no library track"]);
    assert!(queue.window.app.cx.read(|cx| ui.read(cx).album_request().is_none()));
    assert_eq!(queue.window.shown_error(&queue.alert).as_deref(), Some("Something went wrong."));
    queue.finish();
}

#[gpui::test]
async fn a_screen_reader_reads_the_card_then_the_lane(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(entries(&["a", "b"]), None).await;
    queue.plays("Current song");
    queue.window.input.activate_accessibility();
    queue.settle();
    let read: Vec<(String, String)> = queue
        .window
        .input
        .read_in_order()
        .into_iter()
        .filter_map(|node| {
            let aria = &node["aria"];
            Some((aria["role"].as_str()?.to_owned(), aria["label"].as_str()?.to_owned()))
        })
        .collect();
    let expected = [
        ("Button", "Go to now playing"),
        ("Button", "Pause"),
        ("Button", "Clear up next"),
        ("ListItem", "Track a"),
        ("ListItem", "Track b"),
    ];
    let named: Vec<(&str, &str)> = read
        .iter()
        .map(|(role, label)| (role.as_str(), label.as_str()))
        .filter(|node| expected.contains(node))
        .collect();
    assert_eq!(named, expected, "{read:?}");
    queue.finish();
}

/// The queue with two entries in Up next under the card of the playing track.
async fn card_over_rows() -> QueueWindow {
    let mut queue = QueueWindow::open(entries(&["a", "b"]), None).await;
    queue.plays("Current song");
    queue
}

#[gpui::test]
async fn a_pause_renders_only_the_cards_button(_cx: &mut TestAppContext) {
    let mut queue = card_over_rows().await;
    let work = queue.counted(
        WorkBudget::discrete("Core says playback is paused")
            .allow_draws(1, "one draw for core's answer"),
        |_| {},
        |store, cx| store.apply(paused("Current song"), cx),
    );
    assert!(queue.button("Play").is_some());
    assert_eq!(renders(&work, "QueueCardPlayButton"), [1]);
    assert_eq!(renders(&work, "QueueCardTrack"), Vec::<usize>::new());
    assert_eq!(renders(&work, "GpuiProgressStrip"), Vec::<usize>::new());
    assert_eq!(renders(&work, "QueueEntryRow"), Vec::<usize>::new());
    queue.finish();
}

#[gpui::test]
async fn a_new_position_renders_only_the_cards_strip(_cx: &mut TestAppContext) {
    let mut queue = card_over_rows().await;
    let timeline = BridgePlaybackTimeline {
        library: Some(BridgeTimelinePoint {
            track_id: "playing".into(),
            position_ms: 60_000,
            duration_ms: Some(180_000),
            moving: false,
            at_ms: 0,
            seeks: 1,
        }),
        preview: None,
    };
    let work = queue.counted(
        WorkBudget::discrete("Core says where playback is")
            .allow_draws(1, "one draw for core's answer"),
        |_| {},
        |store, cx| store.apply_timeline(timeline, cx),
    );
    assert_eq!(renders(&work, "GpuiProgressStrip"), [1]);
    assert_eq!(renders(&work, "QueueCardTrack"), Vec::<usize>::new());
    assert_eq!(renders(&work, "QueueCardPlayButton"), Vec::<usize>::new());
    assert_eq!(renders(&work, "QueueEntryRow"), Vec::<usize>::new());
    queue.finish();
}
