use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_work_budgets::person_merge_commit;
use gpui::TestAppContext;

use super::{
    merge_stage::{merge_fixtures, open_question, shows, OTHER, WHICH_NAME},
    person_stage::PERSON,
};

#[gpui::test]
fn merge_asks_core_to_merge(cx: &mut TestAppContext) {
    let mut stage = open_question(merge_fixtures(), cx);
    stage.click_within(Role::Button, "Merge", person_merge_commit(), cx);
    assert_eq!(stage.calls("merge_people"), [format!("{:?}", (PERSON, OTHER, "This"))]);
    assert!(!shows(&mut stage, WHICH_NAME), "{:?}", stage.words());
    stage.close();
}
