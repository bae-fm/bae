//! The now playing bar of the main window, opened paused on a track past its pregap.

use bae_gpui_app_host::{now_playing_window::line_of_track, FakeApp};
use bae_gpui_work_budgets::{playback_position_changes, playing_track_changes, press_previous};
use gpui::TestAppContext;

use super::app_stage::{at, click, open, paints, paused_on, says};

/// Presses *Previous* in the bar.
fn previous(app: &mut FakeApp) {
    let button = at(app, "Previous");
    app.interaction(press_previous(), |window| click(window, button));
}

#[gpui::test]
async fn opens_paused_and_previous_steps_back(_cx: &mut TestAppContext) {
    let (current, before) = ("track-1-1-38", "track-1-1-37");
    let mut app = open(|library| library.playback = paused_on(current, "Pregap Track")).await;
    let library = app.host.libraries[0].clone();
    library.publish_timeline(line_of_track(current, 5_000, 0));
    app.settle().unwrap();
    assert!(paints(&mut app, "Pregap Track"));
    assert!(says(&mut app, "Play"));
    assert!(paints(&mut app, "0:05"));

    previous(&mut app);
    assert_eq!(app.host.line.call_count("previous_track"), 1);
    app.counted(playback_position_changes(), |_| {
        library.publish_timeline(line_of_track(current, 0, 0));
    });
    assert!(paints(&mut app, "0:00"));
    assert!(paints(&mut app, "Pregap Track"));
    assert!(says(&mut app, "Play"));

    previous(&mut app);
    app.counted(playing_track_changes(), |_| {
        library.publish_playback(paused_on(before, "Opening Track"));
        library.publish_timeline(line_of_track(before, 0, 0));
    });
    assert!(paints(&mut app, "Opening Track"));
    assert_eq!(app.host.line.call_count("previous_track"), 2);
    app.finish();
}
