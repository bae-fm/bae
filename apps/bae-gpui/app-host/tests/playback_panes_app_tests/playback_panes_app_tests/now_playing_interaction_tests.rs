use bae_gpui_app_host::now_playing_window::{
    line_of_track, paused_track, playback_values, playing_track, BarSetup, BarWindow, PLAYING_TRACK,
};
use bae_gpui_bae_kit::{BridgeAlbumDetailRequest, BridgePlaybackValueState};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_fake_core::RecordedCall;
use bae_gpui_services::ui_store::MainSection;
use bae_gpui_work_budgets::{answered_input, WorkBudget};
use gpui::{point, Modifiers, MouseButton, TestAppContext};

/// The words the window paints, and each control's name.
fn shown(stage: &mut BarWindow) -> (Vec<String>, Vec<String>) {
    let (mut words, mut controls) = (Vec::new(), Vec::new());
    for (semantics, _) in stage.input().painted_semantics() {
        match semantics.role {
            Role::Text => words.extend(semantics.label),
            _ => controls.extend(semantics.label),
        }
    }
    (words, controls)
}

/// The name of the button of the playing track `id`, which says what the bar shows of it.
fn playing_button(id: &str) -> String {
    format!("Now playing, Title {id} by Artist Name")
}

/// What core answers a command with: its next playback values, and the line it then follows.
struct Answer {
    state: Option<BridgePlaybackValueState>,
    line: Option<(&'static str, i64, u64)>,
}

/// Press `control`, check that it makes the call `asked`, and have core answer with `answer`.
/// The press takes two draws, and each answer one more.
fn press(stage: &mut BarWindow, control: &'static str, asked: &str, answer: Answer) {
    let (calls, reads) = (stage.calls.clone(), stage.reads.clone());
    let (values, timeline) = (stage.values.clone(), stage.timeline.clone());
    let answers = usize::from(answer.state.is_some()) + usize::from(answer.line.is_some());
    let asked = RecordedCall::new(asked, "");
    let input = &mut stage.window.input;
    stage.window.app.counted(answered_input(control, answers), move |app| {
        input.click(control);
        app.cx.run_until_parked();
        assert_eq!(calls.calls(), [asked]);
        if let Some(state) = answer.state {
            values.owe(Ok(playback_values(state)));
            assert!(reads.hand_on("subscribe_playback_values"));
            app.cx.run_until_parked();
        }
        if let Some((track, position_ms, seeks)) = answer.line {
            timeline.owe(Ok(line_of_track(track, position_ms, seeks)));
            assert!(reads.hand_on("subscribe_playback_timeline"));
        }
    });
}

async fn play_or_pause(
    from: BridgePlaybackValueState,
    to: BridgePlaybackValueState,
    call: &str,
    then: &str,
) {
    let mut stage = BarWindow::open(BarSetup { state: from, ..Default::default() }).await;
    press(&mut stage, "play-pause", call, Answer { state: Some(to), line: None });
    let (_, controls) = shown(&mut stage);
    assert!(controls.contains(&playing_button(PLAYING_TRACK)), "{controls:?}");
    assert!(controls.iter().any(|name| name == then), "{controls:?}");
    stage.finish();
}

#[gpui::test]
async fn play_shows_pause(_cx: &mut TestAppContext) {
    play_or_pause(paused_track(PLAYING_TRACK), playing_track(PLAYING_TRACK), "resume", "Pause")
        .await;
}

#[gpui::test]
async fn pause_shows_play(_cx: &mut TestAppContext) {
    play_or_pause(playing_track(PLAYING_TRACK), paused_track(PLAYING_TRACK), "pause", "Play").await;
}

/// Press `button` near the start of a track, and check that the bar shows `to`, from its start.
async fn step(button: &'static str, call: &str, to: &'static str) {
    let mut stage =
        BarWindow::open(BarSetup { position_ms: Some(1_000), ..Default::default() }).await;
    let answer = Answer { state: Some(paused_track(to)), line: Some((to, 0, 0)) };
    press(&mut stage, button, call, answer);
    let (words, controls) = shown(&mut stage);
    assert!(controls.contains(&playing_button(to)), "{controls:?}");
    assert!(words.iter().any(|words| words == "0:00"), "{words:?}");
    stage.finish();
}

#[gpui::test]
async fn next_shows_next_track(_cx: &mut TestAppContext) {
    step("next", "next_track", "track-2").await;
}

#[gpui::test]
async fn previous_near_start_shows_preceding_track(_cx: &mut TestAppContext) {
    step("previous", "previous_track", "track-0").await;
}

#[gpui::test]
async fn previous_restarts_the_track(_cx: &mut TestAppContext) {
    let mut stage = BarWindow::open(BarSetup::default()).await;
    let (words, _) = shown(&mut stage);
    assert!(words.iter().any(|words| words == "0:05"), "{words:?}");
    let answer = Answer { state: None, line: Some((PLAYING_TRACK, 0, 0)) };
    press(&mut stage, "previous", "previous_track", answer);
    let (words, controls) = shown(&mut stage);
    assert!(controls.contains(&playing_button(PLAYING_TRACK)), "{controls:?}");
    assert!(words.iter().any(|words| words == "0:00"), "{words:?}");
    assert!(controls.iter().any(|name| name == "Play"), "{controls:?}");
    stage.finish();
}

#[gpui::test]
async fn seek_shows_the_dropped_position(_cx: &mut TestAppContext) {
    let mut stage = BarWindow::open(BarSetup::default()).await;
    let track = stage.input().visual.debug_bounds("seek-bar-track").expect("the seek bar");
    let at = |share: f32| point(track.origin.x + track.size.width * share, track.center().y);
    // The drag passes the drop, so that only the release can seek there.
    let (start, past, end) = (at(0.25), at(0.75), at(0.5));
    let input = &mut stage.window.input;
    let budget = WorkBudget::discrete("Drag the seek bar")
        .allow_draws(4, "the press, the two moves and the release");
    stage.window.app.counted(budget, move |_| {
        input.visual.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
        input.visual.simulate_mouse_move(past, Some(MouseButton::Left), Modifiers::none());
        input.visual.simulate_mouse_move(end, Some(MouseButton::Left), Modifiers::none());
        input.visual.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    });

    let calls = stage.calls.calls();
    let [seek] = &calls[..] else { panic!("one seek: {calls:?}") };
    assert_eq!(seek.name, "seek_by_ratio");
    let ratio: f64 = seek.arguments.parse().expect("a ratio");
    assert!((ratio - 0.5).abs() < 0.01, "{ratio}");
    let (timeline, reads) = (stage.timeline.clone(), stage.reads.clone());
    stage.window.app.counted(WorkBudget::discrete("Core takes the seek"), move |_| {
        timeline.owe(Ok(line_of_track(PLAYING_TRACK, 90_000, 1)));
        assert!(reads.hand_on("subscribe_playback_timeline"));
    });
    let (words, _) = shown(&mut stage);
    assert!(words.iter().any(|words| words == "1:30"), "{words:?}");
    stage.finish();
}

#[gpui::test]
async fn go_to_now_playing_reveals_track(_cx: &mut TestAppContext) {
    let mut stage = BarWindow::open(BarSetup::default()).await;
    let ui = stage.ui.clone();
    stage.window.app.cx.update(|cx| {
        assert_eq!(ui.read(cx).album_request(), None);
        ui.update(cx, |ui, cx| ui.switch_section(MainSection::Importing, cx));
    });
    let (_, controls) = shown(&mut stage);
    assert!(controls.contains(&playing_button(PLAYING_TRACK)), "{controls:?}");

    stage.window.input("Press the playing track", |window| window.click("now-playing-track"));

    stage.window.app.cx.update(|cx| {
        let ui = ui.read(cx);
        assert_eq!(ui.active_section(), MainSection::Library);
        assert_eq!(
            ui.album_request(),
            Some(BridgeAlbumDetailRequest {
                album_id: "album-1".into(),
                chosen_release_id: Some("release-1".into()),
                track_id: Some(PLAYING_TRACK.into()),
            })
        );
    });
    assert_eq!(stage.calls.calls(), []);
    stage.finish();
}
