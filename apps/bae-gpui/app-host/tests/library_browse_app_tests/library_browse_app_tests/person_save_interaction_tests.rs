//! Saving a person's editor and merging two people, in a window of the test's own over a fake
//! library.

use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_work_budgets::{person_edit_press, person_edit_save, person_merge_commit};
use gpui::TestAppContext;

use super::{
    merge_stage::{merge_fixtures, open_question, shows, OTHER, WHICH_NAME},
    person_edit_stage::{
        editing, editor_fixtures, editor_head, open_editor, refusal, refusal_line, type_name,
    },
    person_stage::{PersonStage, PERSON},
};

/// A library whose person's editor is open with the other name "Edited Alias" added.
fn editor_with_an_added_name(cx: &mut TestAppContext) -> PersonStage {
    let mut fixtures = editor_fixtures();
    fixtures.editor.edit.set(PERSON.into(), vec![Ok(editor_head())]);
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);
    type_name(&mut stage, "Edited Alias", cx);
    stage.press(Role::Button, "+ Add", cx);
    stage
}

#[gpui::test]
fn save_writes_the_added_name(cx: &mut TestAppContext) {
    let mut stage = editor_with_an_added_name(cx);

    stage.click_within(Role::Button, "Save", person_edit_save(), cx);

    assert_eq!(stage.people.edits().len(), 1);
    assert_eq!(stage.people.edits()[0].added_names, ["Edited Alias"]);
    assert!(!editing(&mut stage));
    stage.close();
}

#[gpui::test]
fn a_draft_with_no_change_sends_no_call(cx: &mut TestAppContext) {
    let mut stage = PersonStage::open(editor_fixtures(), cx);
    open_editor(&mut stage, cx);

    stage.click_within(Role::Button, "Save", person_edit_press("person-edit-save-nothing"), cx);

    assert!(stage.calls("edit_person").is_empty());
    assert!(!editing(&mut stage));
    stage.close();
}

/// Core refuses an edit with a blank name whole, so *Save* is off while a name is cleared.
#[gpui::test]
fn save_is_off_while_an_other_name_is_blank(cx: &mut TestAppContext) {
    let mut stage = PersonStage::open(editor_fixtures(), cx);
    open_editor(&mut stage, cx);
    stage.window.click("person-other-name-m quill");
    stage.window.shortcut("ctrl-a");
    stage.window.shortcut("backspace");
    stage.settle(cx);

    stage.press(Role::Button, "Save", cx);

    assert!(stage.calls("edit_person").is_empty());
    assert!(editing(&mut stage));
    stage.close();
}

#[gpui::test]
fn a_save_that_fails_keeps_the_draft_and_works_again(cx: &mut TestAppContext) {
    let mut stage = editor_with_an_added_name(cx);
    stage.people.answer_edit(PERSON, Err(refusal()));

    stage.press(Role::Button, "Save", cx);
    assert_eq!(stage.take_error(), Some(refusal_line(&stage, cx)));
    stage.settle(cx);
    assert!(editing(&mut stage));

    stage.people.answer_edit(PERSON, Ok(editor_head()));
    stage.press(Role::Button, "Save", cx);
    let edits = stage.people.edits();
    assert_eq!(edits.len(), 2);
    assert_eq!(edits[1].added_names, ["Edited Alias"]);
    assert!(!editing(&mut stage));
    stage.close();
}

#[gpui::test]
fn saving_goes_on_after_close(cx: &mut TestAppContext) {
    let mut stage = editor_with_an_added_name(cx);
    stage.people.answer_edit(PERSON, Err(refusal()));
    stage.browse.line.hold("edit_person");
    stage.press(Role::Button, "Save", cx);
    stage.press(Role::Button, "Cancel", cx);
    assert!(!editing(&mut stage));

    stage.browse.line.release("edit_person");
    stage.settle(cx);

    assert_eq!(stage.take_error(), Some(refusal_line(&stage, cx)));
    stage.close();
}

/// The editor and then the page have left the window when the save fails, as when the library
/// closed.
#[gpui::test]
fn saving_fails_after_the_library_closes(cx: &mut TestAppContext) {
    let mut stage = editor_with_an_added_name(cx);
    stage.people.answer_edit(PERSON, Err(refusal()));
    stage.browse.line.hold("edit_person");
    stage.press(Role::Button, "Save", cx);
    stage.press(Role::Button, "Cancel", cx);
    stage.release_page(cx);

    stage.browse.line.release("edit_person");
    stage.settle(cx);

    assert_eq!(stage.take_error(), Some(refusal_line(&stage, cx)));
    stage.close();
}

#[gpui::test]
fn merge_asks_core_to_merge(cx: &mut TestAppContext) {
    let mut stage = open_question(merge_fixtures(), cx);
    stage.click_within(Role::Button, "Merge", person_merge_commit(), cx);
    assert_eq!(stage.calls("merge_people"), [format!("{:?}", (PERSON, OTHER, "This"))]);
    assert!(!shows(&mut stage, WHICH_NAME), "{:?}", stage.words());
    stage.close();
}
