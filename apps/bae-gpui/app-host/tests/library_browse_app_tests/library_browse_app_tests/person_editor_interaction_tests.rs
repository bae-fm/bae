//! Working in a person's editor, opened from their page over a fake library.

use bae_gpui_bae_kit::{
    BridgeFetchedSource, BridgePersonSource, BridgePersonSourcePictures, BridgePictureSection,
    BridgePictureSectionState,
};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_work_budgets::{person_edit_press, person_edit_read};
use gpui::TestAppContext;

use super::{
    person_edit_stage::{
        bio_menus, editing, editor_fixtures, editor_head, open_editor, request, type_name,
    },
    person_stage::{add_person, PersonStage, PERSON},
};

fn shows(stage: &mut PersonStage, words: &str) -> bool {
    stage.words().iter().any(|painted| painted == words)
}

/// How many other names the editor lists, each with its *Remove*.
fn names(stage: &mut PersonStage) -> usize {
    stage.words().iter().filter(|word| *word == "Remove").count()
}

#[gpui::test]
fn edit_opens_the_editor(cx: &mut TestAppContext) {
    let mut stage = PersonStage::open(editor_fixtures(), cx);

    open_editor(&mut stage, cx);

    for word in ["Edit", "Person Name", "Discogs", "An English bio.", "Wikipedia", "Other names"] {
        assert!(shows(&mut stage, word), "{word} is not in {:?}", stage.words());
    }
    assert_eq!(stage.calls("subscribe_person_edit_text.set_id"), [format!("{:?}", request(None))]);
    stage.close();
}

#[gpui::test]
fn cancel_closes_the_editor(cx: &mut TestAppContext) {
    let mut stage = PersonStage::open(editor_fixtures(), cx);
    open_editor(&mut stage, cx);

    stage.click_within(Role::Button, "Cancel", person_edit_press("person-edit-cancel"), cx);

    assert!(!editing(&mut stage));
    assert!(stage.calls("edit_person").is_empty());
    stage.close();
}

#[gpui::test]
fn add_adds_the_typed_name(cx: &mut TestAppContext) {
    let mut stage = PersonStage::open(editor_fixtures(), cx);
    open_editor(&mut stage, cx);
    type_name(&mut stage, "Another Alias", cx);

    stage.click_within(Role::Button, "+ Add", person_edit_press("person-add-name"), cx);

    assert_eq!(names(&mut stage), 2);
    stage.close();
}

#[gpui::test]
fn a_blank_other_name_is_not_added(cx: &mut TestAppContext) {
    let mut stage = PersonStage::open(editor_fixtures(), cx);
    open_editor(&mut stage, cx);
    assert_eq!(names(&mut stage), 1);
    type_name(&mut stage, "  ", cx);

    stage.press(Role::Button, "+ Add", cx);

    assert_eq!(names(&mut stage), 1);
    stage.close();
}

/// The language changes while the sources of the English bio have not answered, so their late
/// answer changes no row.
#[gpui::test]
fn a_change_of_language_leaves_a_late_source_answer_unshown(cx: &mut TestAppContext) {
    let mut fixtures = editor_fixtures();
    let menus = bio_menus(BridgePersonSource::Wikipedia, "A bio from before.");
    fixtures.editor.menus.set((PERSON.into(), None), vec![Ok(menus)]);
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);
    stage.browse.line.hold("subscribe_source_menus");
    stage.press(Role::Text, "Wikipedia", cx);

    stage.window.shortcut("escape");
    stage.settle(cx);
    stage.press(Role::Radio, "Svenska", cx);
    stage.browse.line.release("subscribe_source_menus");
    stage.settle(cx);

    assert!(shows(&mut stage, "En svensk bio."));
    assert!(!shows(&mut stage, "A bio from before."));
    stage.close();
}

#[gpui::test]
fn a_picked_source_fills_the_field_and_is_saved_with_it(cx: &mut TestAppContext) {
    let mut fixtures = editor_fixtures();
    let menus = bio_menus(BridgePersonSource::Discogs, "A bio from Discogs.");
    fixtures.editor.menus.set((PERSON.into(), None), vec![Ok(menus)]);
    fixtures.editor.edit.set(PERSON.into(), vec![Ok(editor_head())]);
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);
    stage.click_within(Role::Text, "Wikipedia", person_edit_read("person-source-menu"), cx);

    let choice = (Role::Text, "A bio from Discogs.");
    stage.click_within(choice.0, choice.1, person_edit_press("person-source-pick"), cx);

    assert!(shows(&mut stage, "A bio from Discogs."));
    assert!(!shows(&mut stage, "An English bio."));
    stage.press(Role::Button, "Save", cx);
    let edits = stage.people.edits();
    let bio = edits[0].texts[0].bio.as_ref().expect("the bio is saved");
    assert_eq!(bio.text, "A bio from Discogs.");
    assert_eq!(bio.picked, Some(BridgePersonSource::Discogs));
    stage.close();
}

#[gpui::test]
fn browse_sources_opens_the_pictures(cx: &mut TestAppContext) {
    // Discogs has answered that it needs a key, and Wikimedia Commons is still asked.
    let mut fixtures = editor_fixtures();
    let sources = BridgePersonSourcePictures {
        sections: vec![BridgePictureSection {
            source: BridgeFetchedSource::Discogs,
            state: BridgePictureSectionState::NeedsKey,
        }],
        asking: Some(vec![BridgeFetchedSource::Commons]),
        unreachable: None,
    };
    fixtures.editor.source_pictures.set(PERSON.into(), vec![Ok(sources)]);
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);

    let browse = (Role::Button, "Browse sources…");
    stage.click_within(browse.0, browse.1, person_edit_read("person-browse-sources"), cx);

    // The call that opens the read, and the read it answers with.
    let asked = format!("{PERSON:?}");
    assert_eq!(stage.calls("subscribe_source_pictures"), [asked.clone(), asked]);
    let words = stage.words();
    let at = |start: &str| words.iter().position(|painted| painted.starts_with(start));
    for word in ["Pictures", "Done", "Kept"] {
        assert!(at(word).is_some(), "{word} is not in {words:?}");
    }
    // The line that names the sources still asked is under the sections of those that answered.
    let needs = at("Needs a key").expect("Discogs needs a key");
    let fetching = at("Fetching pictures from").expect("a source is still asked");
    assert!(needs < fetching, "{words:?}");
    stage.close();
}

/// A picture is kept as the person adds it, so *Cancel* leaves it kept.
#[gpui::test]
fn cancel_after_add_picture_leaves_the_picture_kept(cx: &mut TestAppContext) {
    let mut fixtures = editor_fixtures();
    let bytes = b"picture".to_vec();
    let key = (PERSON.into(), bytes.clone());
    fixtures.editor.keep_picture.set(key, vec![Ok("kept-2".into())]);
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);
    stage.press(Role::Button, "Add picture", cx);
    let answer = stage.chosen.borrow_mut().pop().expect("the dialog is open");
    stage.window.visual.update(|window, cx| answer(Ok(Some(bytes)), window, cx));
    stage.settle(cx);

    stage.press(Role::Button, "Cancel", cx);

    assert_eq!(stage.calls("keep_person_picture").len(), 1);
    assert!(stage.calls("edit_person").is_empty());
    assert!(!editing(&mut stage));
    stage.close();
}

#[gpui::test]
fn an_editor_outlives_the_page_that_opened_it(cx: &mut TestAppContext) {
    let mut fixtures = editor_fixtures();
    add_person(&mut fixtures, "person-2", "Second Name", Vec::new(), Vec::new());
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);

    stage.page.update(cx, |page, cx| page.show("person-2".into(), cx));
    stage.settle(cx);

    assert!(shows(&mut stage, "Person Name"));
    assert!(editing(&mut stage));
    stage.close();
}
