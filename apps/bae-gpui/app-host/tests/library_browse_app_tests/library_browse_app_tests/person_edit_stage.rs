//! The editor of a person, opened from their page over a library that answers its reads.

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, strings::Strings, BridgeCatalogSearchState, BridgeError,
    BridgeLinkedRecord, BridgeLinkedSourceMenus, BridgeLinksMenu, BridgeLookupCatalog,
    BridgeOtherName, BridgePersonEditTextRequest, BridgePersonHead, BridgePersonPictures,
    BridgePersonSource, BridgePersonSourceMenus, BridgeTextMenu, BridgeTextMenuRow,
    BridgeTextRowState,
};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_fake_core::FakePeopleFixtures;
pub(super) use bae_gpui_fixtures::person_reads::edit_text as text;
use bae_gpui_fixtures::person_reads::{
    catalog_artist, found_artists, kept_list, kept_picture, text_request, EditorReads,
};
use bae_gpui_work_budgets::{person_edit_open, person_edit_press, person_edit_read};
use gpui::{Entity, Modifiers, MouseButton, TestAppContext};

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

/// MusicBrainz's answer to a search for the person's name: two artists, of which the first is
/// selected.
pub(super) fn person_matches() -> BridgeCatalogSearchState {
    found_artists(vec![
        catalog_artist("mb-1", "Person Name", "the test group"),
        catalog_artist("mb-2", "Person Name", "the other one"),
    ])
}

/// The request for the text of [`PERSON`] in `language`.
pub(super) fn request(language: Option<&str>) -> BridgePersonEditTextRequest {
    text_request(PERSON, language)
}

/// The answer of a person who links a record whose menus are `menus`.
pub(super) fn linked(menus: BridgeLinkedSourceMenus) -> BridgePersonSourceMenus {
    BridgePersonSourceMenus::Linked { menus }
}

/// Menus whose bio row is what `source` gives, and which name no other source.
pub(super) fn bio_menus(source: BridgePersonSource, bio: &str) -> BridgeLinkedSourceMenus {
    let state = BridgeTextRowState::Gives { value: bio.into() };
    BridgeLinkedSourceMenus {
        name: BridgeTextMenu {
            rows: Vec::new(),
            musicbrainz_busy: false,
            unreachable: None,
            discogs_page: None,
        },
        bio: BridgeTextMenu {
            rows: vec![BridgeTextMenuRow { source, state }],
            musicbrainz_busy: false,
            unreachable: None,
            discogs_page: None,
        },
        links: BridgeLinksMenu {
            rows: Vec::new(),
            musicbrainz_busy: false,
            unreachable: None,
            discogs_page: None,
        },
    }
}

/// The failure core answers a save with.
pub(super) fn refusal() -> BridgeError {
    BridgeError::internal("Test refusal")
}

/// The line the alert shows for [`refusal`].
pub(super) fn refusal_line(strings: &Entity<Strings>, cx: &TestAppContext) -> String {
    let error = strings.read_with(cx, |strings, _| refusal().display_error(strings));
    error.expect("a refusal shows").line
}

/// A library that has [`PERSON`] with what their editor reads.
pub(super) fn editor_fixtures() -> FakePeopleFixtures {
    let mut fixtures = FakePeopleFixtures::default();
    add_person(&mut fixtures, PERSON, "Person Name", Vec::new(), Vec::new());
    let reads = EditorReads {
        head: editor_head(),
        pictures: kept_pictures(&[("kept-1", true)]),
        english: text("en", "An English bio."),
        swedish: text("sv", "En svensk bio."),
        search: person_matches(),
    };
    reads.set(&mut fixtures);
    fixtures
}

/// The kept pictures with each id in `pictures`, and whether it is the main one.
pub(super) fn kept_pictures(pictures: &[(&str, bool)]) -> BridgePersonPictures {
    let kept = |&(picture_id, is_main): &(&str, bool)| kept_picture(picture_id, is_main);
    kept_list(pictures.iter().map(kept).collect())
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
    stage.window.activate_accessibility();
    stage.settle(cx);
    let read = stage.window.read_aria().into_iter();
    let pictures = read.filter(|aria| aria["label"] == "Kept in your library");
    pictures.map(|aria| aria["selected"] == true).collect()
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
