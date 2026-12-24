use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory, BridgePersonSectionKind};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_library_kit::PersonSeeAll;
use bae_gpui_work_budgets::person_retry;
use gpui::TestAppContext;

use super::person_stage::{fixtures, list_key, section, works, PersonStage, PERSON};

#[gpui::test]
fn reports_a_failed_read(cx: &mut TestAppContext) {
    let kind = BridgePersonSectionKind::Works;
    let mut fixtures = fixtures(vec![section(kind.clone(), 8, 5)], Vec::new());
    let failed = BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "the read failed");
    fixtures.lists.set(list_key(kind.clone()), vec![Err(failed)]);
    let mut stage = PersonStage::open(fixtures, cx);
    let key = list_key(kind.clone());
    let see_all = PersonSeeAll { person_id: PERSON.into(), section: kind };
    stage.browse.session().update(cx, |session, cx| session.open_see_all(see_all, cx));
    stage.settle(cx);
    stage.window.activate_accessibility();
    stage.settle(cx);
    stage.window.accessible_node("Button", "Retry");
    stage.people.set_list(key, vec![Ok(works(8, false))]);
    let retry = stage.control(Role::Button, "Retry");
    stage.work.take();
    stage.click_at(retry, cx);
    person_retry("person-section-retry").check(&stage.work.take()).unwrap();
    assert!(stage.words().iter().any(|word| word == "Work Title 7"), "{:?}", stage.words());
    stage.close();
}
