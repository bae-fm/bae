//! The editor of a person, opened from their page over a library that answers its reads.

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, BridgeCatalogArtistMatch, BridgeCatalogSays,
    BridgeCatalogSearchState, BridgeEditLanguage, BridgeError, BridgeLinkedRecord, BridgeLinksMenu,
    BridgeLookupCatalog, BridgeOtherName, BridgePersonBio, BridgePersonEditText,
    BridgePersonEditTextRequest, BridgePersonHead, BridgePersonPicture, BridgePersonPictures,
    BridgePersonSource, BridgePersonSourceMenus, BridgeTextMenu, BridgeTextMenuRow,
    BridgeTextRowState,
};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_fake_core::FakePeopleFixtures;
use bae_gpui_work_budgets::{person_edit_open, person_edit_press, person_edit_read};
use gpui::{Modifiers, MouseButton, TestAppContext};
use serde_json::Value;

use super::person_stage::{add_person, head, PersonStage, PERSON};

const OTHER_NAME: &str = "M. Quill";

/// The record of [`PERSON`] at Discogs.
pub(super) fn discogs_record() -> BridgeLinkedRecord {
    BridgeLinkedRecord {
        catalog: BridgeLookupCatalog::Discogs,
        record_id: "284731".into(),
        url: "https://www.discogs.com/artist/284731".into(),
    }
}

/// The person's head, which has the other name [`OTHER_NAME`], a record at Discogs and none at
/// MusicBrainz.
pub(super) fn editor_head() -> BridgePersonHead {
    let mut head = head(PERSON, "Person Name");
    head.also_known_as =
        Some(vec![BridgeOtherName { key: "m quill".into(), name: OTHER_NAME.into() }]);
    head.linked = vec![discogs_record()];
    head.unlinked = vec![BridgeLookupCatalog::MusicBrainz];
    head
}

/// MusicBrainz's answer to a search for a name: two artists, of which the first is selected.
pub(super) fn found_artists() -> BridgeCatalogSearchState {
    let artist = |record_id: &str, disambiguation: &str| BridgeCatalogArtistMatch {
        record_id: record_id.into(),
        name: "Person Name".into(),
        says: BridgeCatalogSays::MusicBrainz {
            disambiguation: Some(disambiguation.into()),
            kind: None,
            country: None,
            begin: None,
            end: None,
        },
    };
    BridgeCatalogSearchState::Found {
        matches: vec![artist("mb-1", "the test group"), artist("mb-2", "the other one")],
        selected_record_id: Some("mb-1".into()),
    }
}

/// The request for the text of [`PERSON`] in `language`.
pub(super) fn request(language: Option<&str>) -> BridgePersonEditTextRequest {
    BridgePersonEditTextRequest { person_id: PERSON.into(), language: language.map(Into::into) }
}

/// The text of the editor's fields in `language`, of a library with English and Svenska.
pub(super) fn text(language: &str, bio: &str) -> BridgePersonEditText {
    let edit_language = |tag: &str, name: &str| BridgeEditLanguage {
        tag: tag.into(),
        name: name.into(),
        selected: tag == language,
    };
    BridgePersonEditText {
        name_source: Some(BridgePersonSource::Discogs),
        links_source: None,
        language: language.into(),
        bio: Some(BridgePersonBio { text: bio.into(), source: BridgePersonSource::Wikipedia }),
        links: Vec::new(),
        languages: Some(vec![edit_language("en", "English"), edit_language("sv", "Svenska")]),
    }
}

/// Menus whose bio row is what `source` gives, and which name no other source.
pub(super) fn bio_menus(source: BridgePersonSource, bio: &str) -> BridgePersonSourceMenus {
    let state = BridgeTextRowState::Gives { value: bio.into() };
    BridgePersonSourceMenus {
        name: BridgeTextMenu { rows: Vec::new(), unreachable: None },
        bio: BridgeTextMenu { rows: vec![BridgeTextMenuRow { source, state }], unreachable: None },
        links: BridgeLinksMenu { rows: Vec::new(), unreachable: None },
    }
}

/// The failure core answers a save with.
pub(super) fn refusal() -> BridgeError {
    BridgeError::internal("Test refusal")
}

/// The line the alert shows for [`refusal`].
pub(super) fn refusal_line(stage: &PersonStage, cx: &TestAppContext) -> String {
    let error = stage.strings.read_with(cx, |strings, _| refusal().display_error(strings));
    error.expect("a refusal shows").line
}

/// A library that has [`PERSON`] with what their editor reads.
pub(super) fn editor_fixtures() -> FakePeopleFixtures {
    let mut fixtures = FakePeopleFixtures::default();
    add_person(&mut fixtures, PERSON, "Person Name", Vec::new(), Vec::new());
    fixtures.head.set(PERSON.into(), vec![Ok(Some(editor_head()))]);
    let pictures = kept_pictures(&[("kept-1", true)]);
    fixtures.editor.pictures.set(PERSON.into(), vec![Ok(pictures)]);
    fixtures.editor.text.set(request(None), vec![Ok(Some(text("en", "An English bio.")))]);
    fixtures.editor.text.set(request(Some("sv")), vec![Ok(Some(text("sv", "En svensk bio.")))]);
    let search = (BridgeLookupCatalog::MusicBrainz, "Person Name".into());
    fixtures.editor.catalog_search.set(search, vec![Ok(found_artists())]);
    fixtures
}

/// The kept pictures with each id in `pictures`, and whether it is the main one.
pub(super) fn kept_pictures(pictures: &[(&str, bool)]) -> BridgePersonPictures {
    let kept = |&(picture_id, is_main): &(&str, bool)| BridgePersonPicture {
        picture_id: picture_id.into(),
        image: None,
        is_main,
        origin_url: None,
    };
    let pictures: Vec<_> = pictures.iter().map(kept).collect();
    let count = u32::try_from(pictures.len()).expect("a few pictures");
    BridgePersonPictures { pictures, count }
}

/// Right-clicks the kept picture at `place` in the editor's row, which opens its menu.
pub(super) fn open_picture_menu(stage: &mut PersonStage, place: usize, cx: &TestAppContext) {
    let painted = stage.window.painted_elements();
    let mut tiles = painted
        .iter()
        .filter(|(role, label, _)| *role == Role::Image && label == "Kept in your library");
    let (_, _, bounds) =
        tiles.nth(place).unwrap_or_else(|| panic!("no picture {place} among {painted:?}"));
    let at = bounds.center();
    stage.work.take();
    stage.window.visual.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    stage.window.visual.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    stage.settle(cx);
    person_edit_press("person-picture-menu").check(&stage.work.take()).unwrap();
}

/// Whether each kept picture a screen reader reads, in order, is the selected one.
pub(super) fn selected_pictures(stage: &mut PersonStage, cx: &TestAppContext) -> Vec<bool> {
    fn walk(tree: &Value, node: &Value, selected: &mut Vec<bool>) {
        if node["aria"]["label"] == "Kept in your library" {
            selected.push(node["aria"]["selected"] == true);
        }
        for child in node["children"].as_array().into_iter().flatten() {
            let child = child.as_str().expect("a child has an id");
            walk(tree, &tree["nodes"][child], selected);
        }
    }
    stage.window.activate_accessibility();
    stage.settle(cx);
    let tree = stage.window.tree();
    let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
    let dialog = nodes
        .values()
        .find(|node| node["aria"]["role"] == "Dialog" && node["aria"]["label"] == "Edit")
        .unwrap_or_else(|| panic!("no editor: {tree}"));
    let mut selected = Vec::new();
    walk(&tree, dialog, &mut selected);
    selected
}

/// Opens the editor from the page's menu.
pub(super) fn open_editor(stage: &mut PersonStage, cx: &TestAppContext) {
    stage.click_within(Role::Popup, "More", person_edit_press("person-menu"), cx);
    stage.click_within(Role::Text, "Edit…", person_edit_open(), cx);
}

/// Whether the editor is open over the page.
pub(super) fn editing(stage: &mut PersonStage) -> bool {
    stage.words().iter().any(|word| word == "Other names")
}

/// Opens the sheet that links the person to a MusicBrainz record.
pub(super) fn open_link(stage: &mut PersonStage, cx: &TestAppContext) {
    let link = (Role::Button, "Link MusicBrainz…");
    stage.click_within(link.0, link.1, person_edit_read("person-link-catalog"), cx);
}

/// Types `name` into the field that adds an other name.
pub(super) fn type_name(stage: &mut PersonStage, name: &str, cx: &TestAppContext) {
    stage.window.click("person-another-name");
    stage.window.type_text(name);
    stage.settle(cx);
}
