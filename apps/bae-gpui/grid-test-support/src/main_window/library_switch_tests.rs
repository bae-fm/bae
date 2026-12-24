//! Spec, §5.6 and §6.4: what a switch of library leaves over the main window.

use bae_gpui_bae_kit::{
    BridgeAudioOutputProblem, BridgeError, BridgeErrorCategory, BridgeOpenError,
    BridgePlaybackErrorReason,
};
use bae_gpui_fake_core::FakeLibrary;
use bae_gpui_work_budgets::{
    failed_switch_from_main_window, open_activity_from_title_bar, playback_failure_over_a_sheet,
    rename_library_from_file_menu, switch_from_main_window,
};
use gpui::TestAppContext;

use super::app_stage::{choose, open_beside, paints, FIRST_ALBUM};

#[gpui::test]
async fn a_switch_closes_an_open_sheet_and_keeps_the_alert_of_a_failure(_cx: &mut TestAppContext) {
    let kept = FakeLibrary::new("library-2");
    let mut app = open_beside(vec![kept], |library| library.playback_write = Some(Ok(()))).await;
    choose(&mut app, "File", "Rename library…", rename_library_from_file_menu());
    let library = app.host.libraries[0].clone();
    app.counted(playback_failure_over_a_sheet(), |_| {
        library.publish_playback_failure(Some(BridgePlaybackErrorReason::AudioOutput {
            problem: BridgeAudioOutputProblem::DeviceUnavailable,
        }));
    });
    app.counted(switch_from_main_window(), |app| app.switch_library("library-2"));
    assert!(app.window.visual.debug_bounds("library-rename-name").is_none());
    assert!(app.window.visual.debug_bounds("alert").is_some(), "the failure's alert stays");
    app.finish();
}

#[gpui::test]
async fn a_switch_that_fails_shows_in_activity(_cx: &mut TestAppContext) {
    let mut broken = FakeLibrary::new("library-2");
    broken.open = Err(BridgeOpenError::Failed {
        error: BridgeError::diagnostic(BridgeErrorCategory::Network, "Fixture failure"),
    });
    let mut app = open_beside(vec![broken], |_| {}).await;
    app.counted(failed_switch_from_main_window(), |app| app.switch_library("library-2"));
    assert!(paints(&mut app, FIRST_ALBUM));
    app.interaction(open_activity_from_title_bar(), |window| window.click("activity-button"));
    assert!(paints(&mut app, "Could not open"));
    app.finish();
}
