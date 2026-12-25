//! Saving a person's editor and merging two people, in a window of the test's own over a fake
//! library.

use std::sync::Arc;

use bae_gpui_bae_kit::{BridgeArtistSummary, BridgeCountLabel};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_work_budgets::{
    person_edit_press, person_edit_save, person_merge_commit, person_save_failed,
};
use gpui::{px, size, AppContext, TestAppContext};

use super::{
    merge_stage::{merge_fixtures, open_question, shows, OTHER, WHICH_NAME},
    person_edit_stage::{
        editing, editor_fixtures, editor_head, open_editor, refusal, refusal_line, type_name,
    },
    person_stage::{control_of, PersonStage, PERSON},
};
use crate::{people_window::Listed, test_strings::english, FakeApp};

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
    assert_eq!(stage.take_error(), Some(refusal_line(&stage.strings, cx)));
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
    stage.show_errors();
    stage.window.activate_accessibility();
    stage.browse.line.hold("edit_person");
    stage.press(Role::Button, "Save", cx);
    stage.press(Role::Button, "Cancel", cx);
    assert!(!editing(&mut stage));

    stage.work.take();
    stage.browse.line.release("edit_person");
    stage.settle(cx);

    person_save_failed().check(&stage.work.take()).unwrap();
    assert_eq!(stage.window.alert_message(), Some(refusal_line(&stage.strings, cx)));
    stage.close();
}

/// Clicks the one control of `role` that the app's window paints as `name`, then settles.
fn press(app: &mut FakeApp, role: Role, name: &str) {
    let at = control_of(&mut app.window, role, name);
    app.window.visual.simulate_click(at, Default::default());
    app.settle().unwrap();
}

/// The app over a library that lists [`PERSON`] as an artist and refuses a save of them, with
/// their editor open over their page and the other name "Edited Alias" added.
async fn app_editing_a_person() -> FakeApp {
    let mut people = editor_fixtures();
    people.editor.edit.set(PERSON.into(), vec![Err(refusal())]);
    let artist = BridgeArtistSummary {
        person_id: PERSON.into(),
        name: "Person Name".into(),
        count_line: BridgeCountLabel { key: "core.count.album".into(), count: 1 },
        image: None,
    };
    let mut library = FakeLibrary::new("library-1");
    library.people = Arc::new(people);
    let listed = Listed { artists: vec![artist], ..Listed::default() };
    library.browse.listing.change(listed.rows(), Vec::new());
    let mut app = FakeApp::open(FakeBridgeHost::with_library(library)).await;
    app.settle().unwrap();
    // The editor's buttons are below the window's first size.
    app.window.resize(size(px(1200.), px(900.)));
    app.settle().unwrap();
    for id in ["library-view", "menu-line-1"] {
        app.window.click(id);
        app.settle().unwrap();
    }
    press(&mut app, Role::Button, "Person Name");
    press(&mut app, Role::Popup, "More");
    press(&mut app, Role::Text, "Edit…");
    app.window.click("person-another-name");
    app.window.type_text("Edited Alias");
    app.settle().unwrap();
    press(&mut app, Role::Button, "+ Add");
    app
}

/// Closing the library closes the editor, and the failure of its save then shows in the window.
#[gpui::test]
async fn saving_fails_after_the_library_closes(_cx: &mut TestAppContext) {
    let mut app = app_editing_a_person().await;
    app.window.activate_accessibility();
    app.host.line.hold_past_close("edit_person");
    press(&mut app, Role::Button, "Save");

    app.root.update(&mut app.cx, |root, _, cx| root.close_library(cx)).unwrap();
    app.settle().unwrap();
    assert!(!app.window.painted_words().iter().any(|word| word == "Other names"));
    // The app's settle wait counts nothing of a closed library, so the step hands on the
    // save's answer itself.
    app.counted(person_save_failed(), |app| {
        app.host.line.release("edit_person");
        assert!(app.host.line.hand_on_next(), "the save owes its answer");
    });

    let strings = app.cx.update(|cx| cx.new(|_| english()));
    assert_eq!(app.window.alert_message(), Some(refusal_line(&strings, &app.cx)));
    app.window.click("alert-answer-0");
    app.settle().unwrap();
    assert_eq!(app.window.alert_message(), None);
    app.finish();
}

#[gpui::test]
fn merge_asks_core_to_merge(cx: &mut TestAppContext) {
    let mut stage = open_question(merge_fixtures(), cx);
    stage.click_within(Role::Button, "Merge", person_merge_commit(), cx);
    assert_eq!(stage.calls("merge_people"), [format!("{:?}", (PERSON, OTHER, "This"))]);
    assert!(!shows(&mut stage, WHICH_NAME), "{:?}", stage.words());
    stage.close();
}
