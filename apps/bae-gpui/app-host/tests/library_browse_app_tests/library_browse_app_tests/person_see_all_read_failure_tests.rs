use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory, BridgePersonSectionKind};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_library_kit::PersonSeeAll;
use bae_gpui_work_budgets::{person_press, person_retry};
use gpui::TestAppContext;

use super::person_stage::{fixtures, list_key, section, works, PersonStage, PERSON};

/// The whole list of a section whose first read failed, and the list's key.
fn failed_see_all(cx: &mut TestAppContext) -> (PersonStage, String) {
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
    (stage, key)
}

#[gpui::test]
fn reports_a_failed_read(cx: &mut TestAppContext) {
    let (mut stage, key) = failed_see_all(cx);
    stage.window.accessible_node("Button", "Retry");
    stage.people.set_list(key, vec![Ok(works(8, false))]);
    let retry = stage.control(Role::Button, "Retry");
    stage.work.take();
    stage.click_at(retry, cx);
    person_retry().check(&stage.work.take()).unwrap();
    assert!(stage.words().iter().any(|word| word == "Work Title 7"), "{:?}", stage.words());
    stage.close();
}

#[gpui::test]
fn details_show_the_failure_s_causes(cx: &mut TestAppContext) {
    let (mut stage, _) = failed_see_all(cx);
    let details = stage.control(Role::Button, "Details");
    stage.work.take();
    stage.click_at(details, cx);
    person_press("person-section-details").check(&stage.work.take()).unwrap();
    let words = stage.words();
    // The alert keeps the last two words of a line together.
    assert!(words.iter().any(|word| word == "the read\u{a0}failed"), "{words:?}");
    stage.close();
}
