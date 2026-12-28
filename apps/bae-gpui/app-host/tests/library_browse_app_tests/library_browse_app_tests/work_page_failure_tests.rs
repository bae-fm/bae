use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_work_budgets::work_retry;
use gpui::TestAppContext;

use super::person_stage::{fixtures, Credits, PersonStage};

#[gpui::test]
fn failed_read_is_shown_and_retried(cx: &mut TestAppContext) {
    let mut fixtures = fixtures(Vec::new(), Vec::new());
    fixtures.works = Some(bae_gpui_app_host::people_fixtures::work_pages());
    let mut stage = PersonStage::open_with_works(fixtures, Credits::default(), cx);
    stage.people.works().fail_next_head(failure());
    stage.browse.ui.update(cx, |ui, cx| ui.open_work("work-0".into(), cx));
    stage.settle(cx);
    let words = stage.words();
    for word in ["Could not load this work", "Details", "Retry"] {
        assert!(words.iter().any(|painted| painted == word), "{word} is not in {words:?}");
    }
    stage.click_within(Role::Button, "Retry", work_retry(), cx);
    let words = stage.words();
    assert!(!words.iter().any(|painted| painted == "Retry"), "{words:?}");
    assert!(words.iter().any(|painted| painted == "Work Title"), "{words:?}");
    assert_eq!(stage.calls("subscribe_work_head.set_id"), [r#""work-0""#, r#""work-0""#]);
    stage.close();
}

/// Each failure after the page showed its work shows in the window's alert, one like the last
/// included.
#[gpui::test]
fn each_failure_over_a_shown_work_is_shown(cx: &mut TestAppContext) {
    let mut fixtures = fixtures(Vec::new(), Vec::new());
    fixtures.works = Some(bae_gpui_app_host::people_fixtures::work_pages());
    let mut stage = PersonStage::open_with_works(fixtures, Credits::default(), cx);
    stage.browse.ui.update(cx, |ui, cx| ui.open_work("work-0".into(), cx));
    stage.settle(cx);
    for _ in 0..2 {
        stage.people.works().fail_parts(failure());
        stage.settle(cx);
        assert!(stage.take_error().is_some());
    }
    stage.close();
}

fn failure() -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "the read failed")
}
