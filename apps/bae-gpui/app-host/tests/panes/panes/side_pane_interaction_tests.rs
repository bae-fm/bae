//! The side pane's tabs, *Close* and the queue's card, as the Mac's
//! `SidePaneInteractionTests` states them.

use bae_gpui_bae_kit::{
    BridgeAlbumDetailRequest, BridgeNowPlayingDisplay, BridgePlaybackValueState, BridgeTrackRating,
};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_fake_core::fake_current_track;
use bae_gpui_services::ui_store::{MainSection, SidePaneTab};
use bae_gpui_work_budgets::{
    answered_input, side_pane_close, side_pane_history_change, side_pane_left_tab_answers,
    side_pane_queue_button, side_pane_queue_heart, side_pane_tab, WorkBudget,
};
use gpui::{
    Bounds, Modifiers, MouseButton, MouseUpEvent, Pixels, PlatformInput, Point, TestAppContext,
};

use super::{
    history_stage::{give_three, play, title, GUEST},
    queue_window::{answer, entries, playing, renders},
    side_pane_window::{SidePaneWindow, PLAYLIST},
};

const HISTORY: &str = "History";
const PLAYLISTS: &str = "Playlists";
const QUEUE: &str = "Queue";
const EMPTY_QUEUE: &str = "No tracks in the queue";

/// Hold the work since it was last counted to `budget`.
fn check(window: &mut SidePaneWindow, budget: WorkBudget) {
    let work = window.window.app.take_work();
    budget.check(&work).unwrap_or_else(|error| panic!("{error}"));
}

/// Check that a screen reader reads the tab `name` as selected.
fn read_as_picked(window: &mut SidePaneWindow, name: &str) {
    window.window.input.activate_accessibility();
    window.settle();
    let read = window.window.input.read_in_order();
    let tab = read
        .iter()
        .find(|node| node["aria"]["role"] == "RadioButton" && node["aria"]["label"] == name)
        .expect("a screen reader reads the tab");
    assert_eq!(tab["aria"]["toggled"], "True");
}

/// A window on `tab` whose queue core has said is empty.
async fn open(tab: SidePaneTab) -> SidePaneWindow {
    let mut window = SidePaneWindow::open(tab, give_three).await;
    window.reports(BridgePlaybackValueState::Stopped);
    window
}

#[gpui::test]
async fn open_queue_shows_queue_and_keeps_the_top_album(_cx: &mut TestAppContext) {
    let mut window = SidePaneWindow::open_with(None, give_three, |_| {}).await;
    window.reports(BridgePlaybackValueState::Stopped);
    assert!(window.find(Role::Radio, QUEUE).is_none());

    window.toggle(side_pane_queue_button("open_queue", 0));

    assert!(window.shows(EMPTY_QUEUE), "{:?}", window.words());
    window.finish();
}

#[gpui::test]
async fn close_queue_with_queue_button_widens_grid(_cx: &mut TestAppContext) {
    let mut window = open(SidePaneTab::Queue).await;

    window.toggle(side_pane_queue_button("close_queue", 0));

    assert!(!window.shows(EMPTY_QUEUE), "{:?}", window.words());
    assert!(window.find(Role::Radio, QUEUE).is_none());
    assert_eq!(window.closed.get(), 0);
    window.finish();
}

#[gpui::test]
async fn close_in_pane_hides_the_pane(_cx: &mut TestAppContext) {
    let mut window = open(SidePaneTab::Queue).await;

    window.press(Role::Button, "Close", side_pane_close());

    assert_eq!(window.closed.get(), 1);
    assert!(window.find(Role::Radio, HISTORY).is_none());
    assert!(!window.shows(EMPTY_QUEUE), "{:?}", window.words());
    window.finish();
}

#[gpui::test]
async fn history_tab_shows_plays(_cx: &mut TestAppContext) {
    let mut window = open(SidePaneTab::Queue).await;

    window.press(Role::Radio, HISTORY, side_pane_tab("Show History", 3));

    assert!(window.shows(&title(1)), "{:?}", window.words());
    assert!(!window.shows(EMPTY_QUEUE), "{:?}", window.words());
    read_as_picked(&mut window, HISTORY);
    window.finish();
}

#[gpui::test]
async fn playlists_tab_shows_playlists(_cx: &mut TestAppContext) {
    let mut window = open(SidePaneTab::Queue).await;

    window.press(Role::Radio, PLAYLISTS, side_pane_tab("Show Playlists", 3));

    assert!(window.shows("No playlists"), "{:?}", window.words());
    assert!(!window.shows(EMPTY_QUEUE), "{:?}", window.words());
    read_as_picked(&mut window, PLAYLISTS);
    window.finish();
}

#[gpui::test]
async fn queue_tab_shows_queue(_cx: &mut TestAppContext) {
    let mut window = open(SidePaneTab::History).await;

    window.press(Role::Radio, QUEUE, side_pane_tab("Show Queue", 0));

    assert!(window.shows(EMPTY_QUEUE), "{:?}", window.words());
    assert!(!window.shows(&title(1)), "{:?}", window.words());
    read_as_picked(&mut window, QUEUE);
    window.finish();
}

#[gpui::test]
async fn play_in_queue_card_shows_pause(_cx: &mut TestAppContext) {
    card_playback(false, "resume").await;
}

#[gpui::test]
async fn pause_in_queue_card_shows_play(_cx: &mut TestAppContext) {
    card_playback(true, "pause").await;
}

/// Press the card's *Play* or *Pause*, then give core's answer.
async fn card_playback(was_playing: bool, call: &str) {
    let mut window = open(SidePaneTab::Queue).await;
    let paused = BridgePlaybackValueState::Paused {
        track: fake_current_track("playing"),
        reason: bae_gpui_bae_kit::BridgePlaybackPauseReason::Manual,
    };
    let playing = BridgePlaybackValueState::Playing { track: fake_current_track("playing") };
    let (before, after) = if was_playing { (playing, paused) } else { (paused, playing) };
    window.reports(before);
    let (pressed, offered) = if was_playing { ("Pause", "Play") } else { ("Play", "Pause") };

    let budget = answered_input("card_playback", 1);
    window.press_answered(Role::Button, pressed, Some(after), budget);

    assert_eq!(window.window.calls(call).len(), 1);
    assert!(window.find(Role::Button, offered).is_some());
    let ui = window.ui.clone();
    assert!(window.window.app.cx.read(|cx| ui.read(cx).album_request().is_none()));
    window.finish();
}

/// Click the queue's card at the point that `place` takes on it, which asks for
/// the playing track and its release.
async fn card_reveals(place: impl FnOnce(&mut SidePaneWindow, Bounds<Pixels>) -> Point<Pixels>) {
    let mut window = open(SidePaneTab::Queue).await;
    let state = playing("Current song");
    let BridgePlaybackValueState::Playing { track } = &state else { unreachable!("playing") };
    let BridgeNowPlayingDisplay::Library { track } = &track.display else {
        unreachable!("the library holds it")
    };
    let request = BridgeAlbumDetailRequest {
        album_id: track.display.album_id.clone(),
        chosen_release_id: Some(track.display.release_id.clone()),
        track_id: Some(track.track_id.clone()),
    };
    window.reports(state.clone());
    let card = window.bounds(Role::Button, "Go to now playing").expect("the card shows");
    let at = place(&mut window, card);
    let ui = window.ui.clone();
    assert_eq!(window.window.app.cx.read(|cx| ui.read(cx).album_request()), None);

    window.press_at(at, None, answered_input("go_to_now_playing_from_queue", 0));

    assert_eq!(window.window.app.cx.read(|cx| ui.read(cx).album_request()), Some(request));
    assert!(window.find(Role::Radio, HISTORY).is_some());
    window.finish();
}

/// A person can click anywhere on the card, so each part of it has its own test.
mod queue_card_reveals_the_playing_track {
    use gpui::{point, px, TestAppContext};

    use super::{card_reveals, Role};

    #[gpui::test]
    async fn from_its_artwork(_cx: &mut TestAppContext) {
        card_reveals(|_, card| point(card.left() + px(32.), card.center().y)).await;
    }

    #[gpui::test]
    async fn from_its_title(_cx: &mut TestAppContext) {
        card_reveals(|window, _| window.find(Role::Text, "Current song").expect("the title shows"))
            .await;
    }

    #[gpui::test]
    async fn from_its_progress_strip(_cx: &mut TestAppContext) {
        card_reveals(|window, _| {
            window.find(Role::Progress, "Playback position").expect("the strip shows")
        })
        .await;
    }

    #[gpui::test]
    async fn from_its_edge(_cx: &mut TestAppContext) {
        card_reveals(|_, card| card.origin + point(px(5.), px(10.))).await;
    }
}

/// Core's value that removes the playing track can arrive after the card offered the click and
/// before the person releases it.
#[gpui::test]
async fn going_to_a_removed_track_says_something_went_wrong(_cx: &mut TestAppContext) {
    let mut window = open(SidePaneTab::Queue).await;
    window.reports(playing("Current song"));
    let at = window.find(Role::Button, "Go to now playing").expect("the card shows");
    window.window.input.visual.simulate_mouse_move(at, None, Modifiers::none());
    let ui = window.ui.clone();
    window.window.app.cx.update(|cx| {
        ui.update(cx, |ui, cx| ui.switch_section(MainSection::Importing, cx));
    });
    window.settle();
    let calls = window.window.app.host.line.calls().len();
    let mut track = fake_current_track("playing");
    track.display = BridgeNowPlayingDisplay::Removed;
    let removed = BridgePlaybackValueState::Playing { track };
    let (store, input) = (window.store.clone(), &mut window.window.input);

    window.window.app.counted(answered_input("go_to_a_removed_track", 1), |_| {
        input.visual.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        // In one update, so that the release reaches the card before it draws again.
        input.visual.update(|window, cx| {
            store.update(cx, |store, cx| store.apply(removed, cx));
            let release = MouseUpEvent {
                position: at,
                button: MouseButton::Left,
                modifiers: Modifiers::none(),
                click_count: 1,
            };
            window.dispatch_event(PlatformInput::MouseUp(release), cx);
        });
    });

    assert_eq!(window.bugs.take(), ["Go to Now Playing ran with no library track"]);
    assert_eq!(window.window.shown_error(&window.alert).as_deref(), Some("Something went wrong."));
    assert_eq!(window.window.app.host.line.calls().len(), calls);
    let ui = window.ui.clone();
    window.window.app.cx.read(|cx| {
        let ui = ui.read(cx);
        assert_eq!(ui.active_section(), MainSection::Importing);
        assert!(ui.album_request().is_none());
    });
    window.finish();
}

#[gpui::test]
async fn each_tab_comes_back_as_it_was_left(_cx: &mut TestAppContext) {
    let mut window = SidePaneWindow::open_with(
        Some(SidePaneTab::History),
        give_three,
        super::side_pane_window::playlist,
    )
    .await;
    let ui = window.ui.clone();
    window.window.app.cx.update(|cx| {
        ui.update(cx, |ui, cx| {
            ui.show_history(Some(GUEST.into()), cx);
            ui.open_playlist(PLAYLIST.into(), cx);
        })
    });
    window.settle();

    // The pane closes and opens again, on the tab and the playlist it was left on.
    window.toggle(side_pane_queue_button("close_playlist", 0));
    window.toggle(side_pane_queue_button("reopen_playlist", 2));
    assert!(window.find(Role::Button, "Back to Playlists").is_some(), "the playlist is open");

    window.press(Role::Radio, HISTORY, side_pane_tab("Show History again", 3));
    assert!(window.shows(&title(3)), "the guest's play: {:?}", window.words());
    assert!(!window.shows(&title(1)), "{:?}", window.words());
    window.finish();
}

#[gpui::test]
async fn a_change_of_tab_during_a_read_shows_no_row_of_the_earlier_tab(_cx: &mut TestAppContext) {
    let mut window = open(SidePaneTab::Queue).await;
    let line = window.window.app.host.line.clone();
    let held = ["subscribe_list_count", "subscribe_list_view"];
    for operation in held {
        line.hold(operation);
    }

    // The window cannot settle while the reads are held, so each step runs what is ready and
    // counts its own work.
    for (tab, press) in [(HISTORY, "Show History held"), (QUEUE, "Show Queue held")] {
        let at = window.find(Role::Radio, tab).expect("the tabs show");
        window.window.input.visual.simulate_mouse_move(at, None, gpui::Modifiers::none());
        window.window.app.cx.run_until_parked();
        window.window.app.take_work();
        window.window.input.visual.simulate_click(at, gpui::Modifiers::none());
        window.window.app.cx.run_until_parked();
        check(&mut window, side_pane_tab(press, 0));
    }
    for operation in held {
        line.release(operation);
    }
    window.settle();
    check(&mut window, side_pane_left_tab_answers());

    assert!(window.shows(EMPTY_QUEUE), "{:?}", window.words());
    assert!(!window.shows(&title(1)), "{:?}", window.words());
    window.finish();
}

#[gpui::test]
async fn a_change_of_history_renders_nothing_under_the_queue(_cx: &mut TestAppContext) {
    let mut window = open(SidePaneTab::History).await;
    window.press(Role::Radio, QUEUE, side_pane_tab("Show Queue", 0));

    let history = window.history.clone();
    window.window.app.counted(side_pane_history_change(), |_| {
        history.give(None, vec![play(4, GUEST, 1, true)], super::history_stage::menu(None));
    });

    assert!(window.shows(EMPTY_QUEUE), "{:?}", window.words());
    window.finish();
}

/// A change of one row renders that row alone only while each view above it is uncached.
#[gpui::test]
async fn a_heart_on_a_queued_track_renders_only_its_row(_cx: &mut TestAppContext) {
    let mut window = open(SidePaneTab::Queue).await;
    let mut queued = entries(&["a", "b", "c"]);
    for entry in &mut queued {
        entry.track.rating = BridgeTrackRating::Heart { hearted: false };
    }
    let mut hearted = queued.clone();
    hearted[1].track.rating = BridgeTrackRating::Heart { hearted: true };
    let store = window.store.clone();
    let give = |window: &mut SidePaneWindow, queued| {
        window.window.app.cx.update(|cx| {
            store.update(cx, |store, cx| answer(store, queued, false, false, cx));
        });
    };
    give(&mut window, queued);
    window.settle();

    let work = window.window.app.counted(side_pane_queue_heart(), |app| {
        app.cx.update(|cx| {
            store.update(cx, |store, cx| answer(store, hearted, false, false, cx));
        });
    });

    assert_eq!(renders(&work, "QueueEntryRow"), [1]);
    assert!(window.find(Role::Image, "Hearted").is_some(), "{:?}", window.words());
    window.finish();
}

#[gpui::test]
async fn the_pane_names_its_controls_in_order(_cx: &mut TestAppContext) {
    let mut window = open(SidePaneTab::Queue).await;
    window.window.input.activate_accessibility();
    window.settle();

    let read = window.window.input.read_in_order();
    let names: Vec<_> = read
        .iter()
        .filter(|node| {
            let role = &node["aria"]["role"];
            role == "RadioButton" || role == "Button"
        })
        .map(|node| node["aria"]["label"].as_str().expect("a name").to_owned())
        .collect();
    assert_eq!(names, [QUEUE, PLAYLISTS, HISTORY, "Close"]);

    // Tab reaches the shown tab, then *Close*.
    let mut focused = Vec::new();
    for _ in 0..2 {
        window.window.input.shortcut("tab");
        window.settle();
        focused.push(window.window.input.focused_aria()["label"].clone());
    }
    assert_eq!(focused, [QUEUE, "Close"]);
    window.finish();
}
