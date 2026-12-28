use bae_gpui_bae_kit::{
    BridgeError, BridgeErrorCategory, BridgeListedRows, BridgePersonSectionKind,
};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_library_kit::PersonSeeAll;
use bae_gpui_work_budgets::{person_press, person_retry};
use gpui::TestAppContext;

use super::person_stage::{fixtures, section, works, PersonStage, PERSON};

/// The whole list of a section whose first read failed, and the section.
fn failed_see_all(cx: &mut TestAppContext) -> (PersonStage, BridgePersonSectionKind) {
    let kind = BridgePersonSectionKind::Works;
    let mut fixtures = fixtures(vec![section(kind.clone(), 8, 5)], Vec::new());
    let failed = BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "the read failed");
    fixtures.set_section_list(PERSON, &kind, vec![Err::<BridgeListedRows, _>(failed)]);
    let mut stage = PersonStage::open(fixtures, cx);
    let see_all = PersonSeeAll { person_id: PERSON.into(), section: kind.clone() };
    stage.browse.session().update(cx, |session, cx| session.open_see_all(see_all, cx));
    stage.settle(cx);
    stage.window.activate_accessibility();
    stage.settle(cx);
    (stage, kind)
}

#[gpui::test]
fn reports_a_failed_read(cx: &mut TestAppContext) {
    let (mut stage, kind) = failed_see_all(cx);
    stage.window.accessible_node("Button", "Retry");
    stage.people.set_section_list(PERSON, &kind, vec![Ok(works(8, 5, false))]);
    stage.click_within(Role::Button, "Retry", person_retry(), cx);
    assert!(stage.words().iter().any(|word| word == "Work Title 7"), "{:?}", stage.words());
    stage.close();
}

#[gpui::test]
fn details_show_why_a_whole_list_failed(cx: &mut TestAppContext) {
    let (mut stage, _) = failed_see_all(cx);
    stage.click_within(Role::Button, "Details", person_press("person-section-details"), cx);
    let words = stage.words();
    // The alert keeps the last two words of a line together.
    assert!(words.iter().any(|word| word == "the read\u{a0}failed"), "{words:?}");
    stage.close();
}
