use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_work_budgets::work_retry;
use gpui::TestAppContext;

use super::person_stage::{fixtures, Credits, PersonStage};

#[gpui::test]
fn failed_read_is_shown_and_retried(cx: &mut TestAppContext) {
    let mut fixtures = fixtures(Vec::new(), Vec::new());
    fixtures.works = Some(super::work_page_interaction_tests::pages());
    let mut stage = PersonStage::open_with_works(fixtures, Credits::default(), cx);
    let failed = BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "the read failed");
    stage.people.works().fail_next_head(failed);
    stage.browse.ui.update(cx, |ui, cx| ui.open_work("work-0".into(), cx));
    stage.settle(cx);
    let words = stage.words();
    for word in ["Could not load this work", "Details", "Retry"] {
        assert!(words.iter().any(|painted| painted == word), "{word} is not in {words:?}");
    }
    let retry = stage.control(Role::Button, "Retry");
    stage.work.take();
    stage.click_at(retry, cx);
    work_retry("work-retry").check(&stage.work.take()).unwrap();
    let words = stage.words();
    assert!(!words.iter().any(|painted| painted == "Retry"), "{words:?}");
    assert!(words.iter().any(|painted| painted == "Work Title"), "{words:?}");
    assert_eq!(stage.calls("subscribe_work_head.set_id"), ["work-0", "work-0"]);
    stage.close();
}
