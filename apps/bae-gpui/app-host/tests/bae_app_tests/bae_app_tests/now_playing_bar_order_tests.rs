//! The order the now playing bar's controls are read in and take the keys in, as the board
//! lists them: the track, the transport, the seek bar, then Play on, Queue, Mute and Volume.

use bae_gpui_app_host::now_playing_window::{BarSetup, BarWindow};
use gpui::TestAppContext;

#[gpui::test]
async fn seek_bar_before_right_controls(_cx: &mut TestAppContext) {
    let mut stage = BarWindow::open(BarSetup::default()).await;
    let names: Vec<String> = stage
        .input()
        .painted_semantics()
        .into_iter()
        .filter_map(|(semantics, _)| semantics.label)
        .collect();
    let at = |wanted: &str| {
        names
            .iter()
            .position(|name| name.starts_with(wanted))
            .unwrap_or_else(|| panic!("looking for {wanted} in {names:?}"))
    };
    let order = [
        "Now playing, ",
        "Shuffle",
        "Previous",
        "Play",
        "Next",
        "Repeat",
        "Position",
        "Play on",
        "Queue",
        "Mute",
        "Volume",
    ];
    // "Play" also starts "Play on…", which comes later.
    let places: Vec<usize> = order.iter().map(|name| at(name)).collect();
    assert!(places.is_sorted(), "listed {names:?} at {places:?}");
    stage.finish();
}

/// Tab reaches the track, the transport, the seek bar, then the controls at the right.
#[gpui::test]
async fn the_keyboard_reaches_the_bar_in_reading_order(_cx: &mut TestAppContext) {
    let mut stage = BarWindow::open(BarSetup::default()).await;
    stage.input().activate_accessibility();
    stage.window.app.settle().expect("the window settles");
    let mut focused = Vec::new();
    loop {
        stage.window.input("Tab to the next control", |window| window.shortcut("tab"));
        let tree = stage.input().tree();
        let node = tree["gpui_focus"].as_str().expect("a control has the keyboard");
        let name = tree["nodes"][node]["aria"]["label"].as_str().expect("the control has a name");
        if focused.first().is_some_and(|first| first == name) {
            break;
        }
        focused.push(name.to_owned());
        assert!(focused.len() < 20, "Tab never came back to the first control: {focused:?}");
    }
    assert_eq!(
        focused,
        [
            "Now playing, Title track-1 by Artist Name",
            "Shuffle",
            "Previous",
            "Play",
            "Next",
            "Repeat",
            "Position",
            "Play on…",
            "Queue",
            "Mute",
            "Volume",
        ]
    );
    stage.finish();
}
