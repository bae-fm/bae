use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory, BridgePersonSectionKind};
use bae_gpui_library_kit::PersonSeeAll;
use gpui::TestAppContext;

use super::person_stage::{fixtures, list_key, section, PersonStage, PERSON};

#[gpui::test]
fn reports_a_failed_read(cx: &mut TestAppContext) {
    let kind = BridgePersonSectionKind::Works;
    let mut fixtures = fixtures(vec![section(kind.clone(), 8, 5)], Vec::new());
    let failed = BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "the read failed");
    fixtures.lists.set(list_key(kind.clone()), vec![Err(failed)]);
    let mut stage = PersonStage::open(fixtures, cx);
    let see_all = PersonSeeAll { person_id: PERSON.into(), section: kind };
    stage.browse.session().update(cx, |session, cx| session.open_see_all(see_all, cx));
    stage.settle(cx);
    stage.window.activate_accessibility();
    stage.settle(cx);
    stage.window.accessible_node("Button", "Retry");
    stage.close();
}
