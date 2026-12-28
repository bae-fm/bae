//! A person dragging the window's edge while a page or one of its whole lists is open.

use bae_gpui_bae_kit::BridgePersonSectionKind;
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_work_budgets::person_drag;
use gpui::{px, size, TestAppContext};

use super::person_stage::{albums, fixtures, section, PersonStage, PERSON};

/// How far the window narrows, a point at a time.
const STEPS: usize = 30;

fn stage(cx: &mut TestAppContext) -> PersonStage {
    let kind = BridgePersonSectionKind::Albums;
    let mut fixtures = fixtures(vec![section(kind.clone(), 40, 12)], Vec::new());
    fixtures.set_section_list(PERSON, &kind, vec![Ok(albums(40))]);
    PersonStage::open(fixtures, cx)
}

/// Narrow the window from `width` a point at a time, and check that the page reads its sections
/// again `retargets` times and neither its text nor a picture again, within the drag's budget.
fn drag(mut stage: PersonStage, width: f32, retargets: usize, cx: &mut TestAppContext) {
    stage.window.resize(size(px(width), px(700.)));
    stage.settle(cx);
    let sections = stage.calls("subscribe_person_listing").len();
    let images = stage.calls("fetch_library_image_bytes").len();
    let texts = stage.calls("subscribe_person_shown_text").len();
    stage.work.take();
    for step in 1..=STEPS {
        stage.window.resize(size(px(width - step as f32), px(700.)));
        stage.settle(cx);
    }
    assert_eq!(stage.calls("subscribe_person_listing").len() - sections, retargets);
    assert_eq!(stage.calls("fetch_library_image_bytes").len(), images);
    assert_eq!(stage.calls("subscribe_person_shown_text").len(), texts);
    person_drag(STEPS, retargets).check(&stage.work.take()).unwrap();
    stage.close();
}

/// The preview's tiles go from four in a row to three where the window gets narrower than 898.
#[gpui::test]
fn page_body(cx: &mut TestAppContext) {
    let stage = stage(cx);
    drag(stage, 912., 1, cx);
}

/// The whole list's tiles go from six in a row to five where the window gets narrower than 996,
/// which reads no sections: only the preview's count of tiles does.
#[gpui::test]
fn see_all_body(cx: &mut TestAppContext) {
    let mut stage = stage(cx);
    stage.press(Role::Link, "See all", cx);
    drag(stage, 1000., 0, cx);
}
