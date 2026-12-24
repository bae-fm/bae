use std::sync::Arc;

use bae_gpui_app_host::now_playing_window::{BarSetup, BarWindow};
use bae_gpui_bae_kit::{
    BridgeNowPlayingDisplay, BridgeNowPlayingTrack, BridgePlaybackValueState, BridgePlayingTrack,
};
use bae_gpui_services::{
    now_playing_navigation_action::NowPlayingNavigationAction, ui_store::MainSection,
};
use gpui::{AppContext, TestAppContext};

/// Core's value that removes the playing track can arrive after the view drew Go to Now Playing
/// enabled and before the person chooses it.
#[gpui::test]
async fn going_to_a_removed_track_says_something_went_wrong(_cx: &mut TestAppContext) {
    let removed = BridgePlaybackValueState::Playing {
        track: BridgeNowPlayingTrack {
            track: BridgePlayingTrack {
                track_id: "playing-track".into(),
                duration_ms: Some(180_000),
            },
            display: BridgeNowPlayingDisplay::Removed,
        },
    };
    let stage = BarWindow::open(BarSetup { state: removed, ..Default::default() }).await;
    let (ui, store, bugs) = (stage.ui.clone(), stage.store.clone(), stage.bugs.clone());
    let window = stage.window.window.window_id();
    stage.window.app.cx.update(|cx| {
        ui.update(cx, |ui, cx| ui.switch_section(MainSection::Importing, cx));
        let strings = cx.new(|_| bae_gpui_app_host::test_strings::english());
        NowPlayingNavigationAction::new(store, ui.clone(), strings, Arc::clone(&bugs) as _)
            .perform(window, cx);
    });
    stage.window.app.settle().expect("the window settles");

    let operations: Vec<String> =
        bugs.reports().into_iter().map(|(operation, _)| operation).collect();
    assert_eq!(operations, ["NowPlayingNavigationAction.perform"]);
    stage.window.app.cx.update(|cx| {
        assert_ne!(ui.read(cx).active_section(), MainSection::Library);
    });
    assert_eq!(stage.window.shown_error(&stage.alert).as_deref(), Some("Something went wrong."));
    stage.finish();
}
