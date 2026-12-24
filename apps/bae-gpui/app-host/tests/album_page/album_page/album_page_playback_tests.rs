use bae_gpui_bae_kit::BridgeCurrentTrackState;

use super::*;

async fn four_tracks() -> Stage {
    Stage::open(one_side(4, BridgeTrackRating::Hidden), |_| {}).await
}

/// The four tracks with `number` as the current one.
fn current(number: usize, state: BridgeCurrentTrackState) -> BridgeAlbumTrackList {
    let mut list = one_side(4, BridgeTrackRating::Hidden);
    list.track_groups[0].tracks[number - 1].current = Some(state);
    list
}

#[gpui::test]
async fn double_click_plays_from_the_track(_cx: &mut TestAppContext) {
    let mut stage = four_tracks().await;
    stage.click_row(album_page_press("Press a track", 0), 3, Modifiers::none());
    let at = stage.center(row(3));
    stage.window.counted(album_page_press("Double-click a track", 0), |window| {
        let (position, button, modifiers) = (at, MouseButton::Left, Modifiers::none());
        window.visual.simulate_event(MouseDownEvent {
            position,
            button,
            modifiers,
            click_count: 2,
            first_mouse: false,
        });
        window.visual.simulate_event(MouseUpEvent { position, button, modifiers, click_count: 2 });
    });
    assert_eq!(stage.window.calls("play_release"), [r#"release-1, Some("track-3"), false"#]);
    stage.show(
        album_page_press("Show the track playing", 0),
        current(3, BridgeCurrentTrackState::Playing),
    );
    assert!(stage.row_labels(3).contains(&"Now playing".to_owned()));
    stage.finish();
}

#[gpui::test]
async fn play_in_the_menu_plays_from_the_track(_cx: &mut TestAppContext) {
    let mut stage = four_tracks().await;
    stage.open_menu(2);
    stage.press_line("menu-line-0", 0);
    assert_eq!(stage.window.calls("play_release"), [r#"release-1, Some("track-2"), false"#]);
    stage.finish();
}

#[gpui::test]
async fn play_picked_plays_them(_cx: &mut TestAppContext) {
    let mut stage = four_tracks().await;
    stage.pick([3, 2]);
    stage.open_menu(3);
    stage.press_line("menu-line-0", 0);
    let tracks = ["track-2", "track-3"];
    assert_eq!(stage.window.calls("play_picked_tracks"), [format!("Release, {tracks:?}")]);
    stage.finish();
}

#[gpui::test]
async fn play_next_in_the_menu_puts_the_track_first(_cx: &mut TestAppContext) {
    let mut stage = four_tracks().await;
    stage.open_menu(2);
    stage.press_line("menu-line-1", 0);
    let tracks = ["track-2"];
    assert_eq!(stage.window.calls("add_picked_next"), [format!("Release, {tracks:?}")]);
    stage.finish();
}

#[gpui::test]
async fn add_to_queue_in_the_menu_puts_the_track_last(_cx: &mut TestAppContext) {
    let mut stage = four_tracks().await;
    stage.open_menu(2);
    stage.press_line("menu-line-2", 0);
    let tracks = ["track-2"];
    assert_eq!(stage.window.calls("add_picked_to_queue"), [format!("Release, {tracks:?}")]);
    stage.finish();
}

#[gpui::test]
async fn play_picked_next_puts_them_first(_cx: &mut TestAppContext) {
    let mut stage = four_tracks().await;
    stage.pick([3, 2]);
    stage.open_menu(3);
    stage.press_line("menu-line-1", 0);
    let tracks = ["track-2", "track-3"];
    assert_eq!(stage.window.calls("add_picked_next"), [format!("Release, {tracks:?}")]);
    stage.finish();
}

#[gpui::test]
async fn add_picked_to_queue_puts_them_last(_cx: &mut TestAppContext) {
    let mut stage = four_tracks().await;
    stage.pick([3, 2]);
    stage.open_menu(3);
    stage.press_line("menu-line-2", 0);
    let tracks = ["track-2", "track-3"];
    assert_eq!(stage.window.calls("add_picked_to_queue"), [format!("Release, {tracks:?}")]);
    stage.finish();
}

#[gpui::test]
async fn the_lead_pauses_and_resumes_the_playing_track(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(current(2, BridgeCurrentTrackState::Playing), |_| {}).await;
    stage.rest_pointer_on(2);
    stage.press_line("track-play", 0);
    assert_eq!(stage.window.calls("pause").len(), 1);
    stage.show(
        album_page_press("Show the track paused", 0),
        current(2, BridgeCurrentTrackState::Paused),
    );
    stage.press_line("track-play", 0);
    assert_eq!(stage.window.calls("resume").len(), 1);
    stage.finish();
}
