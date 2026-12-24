//! The queue's card of the playing track, and the line of an empty queue.

use bae_gpui_bae_kit::{BridgeNowPlayingDisplay, BridgePlaybackValueState};
use bae_gpui_fake_core::fake_current_track;
use gpui::{Modifiers, MouseButton, TestAppContext};

use super::queue_window::{entries, QueueWindow};

#[gpui::test]
async fn the_card_names_the_track_and_goes_to_it(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(Vec::new(), None).await;
    queue.plays("Current song");
    let words = queue.words();
    assert!(words.contains(&"Current song".into()), "{words:?}");
    assert!(words.contains(&"Artist Name".into()), "{words:?}");
    assert!(words.contains(&"No tracks in the queue".into()), "{words:?}");
    queue.press("Go to now playing");
    assert_eq!(queue.went.get(), 1);
    queue.finish();
}

#[gpui::test]
async fn the_cards_pause_pauses_and_goes_nowhere(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::open(Vec::new(), None).await;
    queue.plays("Current song");
    queue.press("Pause");
    assert_eq!(queue.window.calls("pause").len(), 1);
    assert_eq!(queue.went.get(), 0);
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
