use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeBioEdit, BridgeError, BridgeLinksEdit, BridgeNameChange, BridgeNameEdit,
    BridgePersonSource,
};
use bae_gpui_bae_kit_services::{PersonEditDraft, PersonWrites};
use bae_gpui_fake_core::{FakePeople, FakePeopleFixtures, OwedAnswers};
use bae_gpui_test_support::Settling;
use gpui::TestAppContext;

#[gpui::test]
async fn untouched_writes_nothing(cx: &mut TestAppContext) {
    let draft = PersonEditDraft::default();
    assert!(draft.edit(None).is_none());

    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let people = Arc::new(FakePeople::new(line.clone(), Arc::default()));
    let save = people.save("person-1".into(), &draft, None);
    let task = cx.background_executor.spawn(save);
    settling.wait(cx, |_| 0).unwrap();
    task.await.unwrap();
    assert!(line.calls().is_empty());
}

#[test]
fn rename_goes_by_key() {
    let mut draft = PersonEditDraft::default();
    draft.rename("key-1".into(), "M. Quill".into());
    let edit = draft.edit(None).unwrap();
    assert!(edit.name.is_none());
    assert!(edit.texts.is_empty());
    assert!(
        matches!(&edit.name_changes["key-1"], BridgeNameChange::Rename { name } if name == "M. Quill")
    );
}

#[test]
fn remove_wins_over_rename() {
    let mut draft = PersonEditDraft::default();
    draft.rename("key-1".into(), "M. Quill".into());
    draft.remove("key-1".into());
    let edit = draft.edit(None).unwrap();
    assert!(matches!(&edit.name_changes["key-1"], BridgeNameChange::Remove));
}

#[test]
fn added_name_goes_along() {
    let mut draft = PersonEditDraft::default();
    draft.added_names.push("Mara Q.".into());
    let edit = draft.edit(None).unwrap();
    assert_eq!(edit.added_names, ["Mara Q."]);
    assert_eq!(draft.edit(Some("Quill".into())).unwrap().added_names, ["Mara Q.", "Quill"]);
    assert!(edit.name_changes.is_empty());
}

#[test]
fn picked_bio_goes_with_source() {
    let mut draft = PersonEditDraft::default();
    draft.text("sv".into()).bio = Some(BridgeBioEdit {
        text: "En sångerska.".into(),
        picked: Some(BridgePersonSource::Wikipedia),
    });
    let edit = draft.edit(None).unwrap();
    let text = &edit.texts[0];
    assert_eq!(text.language, "sv");
    let bio = text.bio.as_ref().unwrap();
    assert_eq!(bio.text, "En sångerska.");
    assert_eq!(bio.picked, Some(BridgePersonSource::Wikipedia));
    assert!(text.links.is_none());
}

#[test]
fn picked_name_and_links() {
    let mut draft = PersonEditDraft::default();
    draft.name = Some(BridgeNameEdit {
        name: "Mara Quill".into(),
        source: Some(BridgePersonSource::Discogs),
    });
    draft.text("en".into()).links = Some(BridgeLinksEdit {
        urls: vec!["https://example.com/a".into()],
        source: Some(BridgePersonSource::MusicBrainz),
    });
    let edit = draft.edit(None).unwrap();
    let name = edit.name.unwrap();
    assert_eq!(name.name, "Mara Quill");
    assert_eq!(name.source, Some(BridgePersonSource::Discogs));
    let text = &edit.texts[0];
    let links = text.links.as_ref().unwrap();
    assert_eq!(links.urls, ["https://example.com/a"]);
    assert_eq!(links.source, Some(BridgePersonSource::MusicBrainz));
    assert!(text.bio.is_none());
}

#[gpui::test]
async fn save_submits_once_and_preserves_the_failed_draft(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let mut fixtures = FakePeopleFixtures::default();
    fixtures.editor.edit.set("person-1".into(), vec![Err(BridgeError::internal("Save failed"))]);
    let people = Arc::new(FakePeople::new(line.clone(), Arc::new(fixtures)));
    let mut draft = PersonEditDraft::default();
    draft.added_names.push("Mara Q.".into());
    assert!(draft.is_savable(None));

    let save = cx.executor().spawn(people.clone().save("person-1".into(), &draft, None));
    settling.wait(cx, |_| 0).unwrap();
    assert!(save.await.is_err());
    assert_eq!(people.edits().len(), 1);
    assert_eq!(people.edits()[0].added_names, ["Mara Q."]);
    assert_eq!(draft.added_names, ["Mara Q."]);
    assert_eq!(line.calls().iter().filter(|call| call.name == "edit_person").count(), 1);
}
