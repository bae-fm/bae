use bae_gpui_bae_kit::{bridge_words::LocalizedFailure, BridgeError};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::window_stage::WindowStage;
use crate::test_strings::english;

/// The window with the menu of `album`, release `index`, open.
async fn menu_of(album: &str, index: usize) -> WindowStage {
    let mut stage = WindowStage::open().await;
    stage.open_menu(album, index, 2);
    stage
}

#[gpui::test]
async fn asks_before_unpinning(_cx: &mut TestAppContext) {
    let mut stage = menu_of("Album 03", 3).await;

    stage.choose("Ask to unpin", "Unpin", 1);

    stage.window.input.activate_accessibility();
    stage.window.input.accessible_node("AlertDialog", "Unpin Album 03?");
    assert!(stage.calls("unpin_releases").is_empty());
    stage.finish();
}

#[gpui::test]
async fn unpins_release(_cx: &mut TestAppContext) {
    let mut stage = menu_of("Album 03", 3).await;
    stage.choose("Ask to unpin", "Unpin", 1);

    stage.answer_question("Unpin", "alert-answer-0");

    assert_eq!(stage.calls("unpin_releases"), [r#"["rel-row-3"]"#]);
    stage.finish();
}

#[gpui::test]
async fn asks_before_moving_to_cloud(_cx: &mut TestAppContext) {
    let mut stage = menu_of("Album 01", 1).await;

    stage.choose("Ask to move to cloud", "Move to cloud", 1);

    stage.answer_question("Cancel", "alert-answer-1");
    assert!(stage.calls("upload_releases").is_empty());
    stage.finish();
}

#[gpui::test]
async fn moves_to_cloud(_cx: &mut TestAppContext) {
    let mut stage = menu_of("Album 01", 1).await;
    stage.choose("Ask to move to cloud", "Move to cloud", 1);

    stage.answer_question("Move to cloud", "alert-answer-0");

    assert_eq!(stage.calls("upload_releases"), [r#"["rel-row-1"]"#]);
    stage.finish();
}

#[gpui::test]
async fn pins_release(_cx: &mut TestAppContext) {
    let mut stage = menu_of("Album 02", 2).await;

    stage.choose("Pin", "Pin", 0);

    assert_eq!(stage.calls("queue_pin_releases"), [r#"["rel-row-2"]"#]);
    stage.finish();
}

#[gpui::test]
async fn error_reported_to_this_window_opens_its_alert_here(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    stage.window.input.activate_accessibility();
    let window = stage.window.window.window_id();
    let alert = stage.alert.clone();
    let error = BridgeError::config("The disk is full".to_owned());
    let error = error.display_error(&english()).expect("a config error shows");

    let budget = WorkBudget::discrete("Report an error");
    stage.window.counted(budget, |input| {
        input.visual.update(|_, cx| {
            alert.update(cx, |alert, cx| alert.report(window, error, None, cx));
        });
    });

    assert!(stage.window.input.alert_message().is_some());
    stage.finish();
}
