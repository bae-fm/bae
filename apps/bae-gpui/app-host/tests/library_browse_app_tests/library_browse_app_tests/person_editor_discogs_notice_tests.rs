//! Discogs' data notice in a person's editor: after the fields, at the end of a field's source
//! menu, under Discogs' matches in the Link sheet, and where the notice leaves with the keys on
//! it.

use bae_gpui_bae_kit::{
    bridge_discogs_data_notice, BridgeCatalogArtistMatch, BridgeCatalogSays,
    BridgeCatalogSearchState, BridgeLookupCatalog, BridgePersonEditText, BridgePersonSource,
};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_work_budgets::{person_edit_press, person_edit_read};
use gpui::TestAppContext;

use super::{
    person_edit_stage::{
        bio_menus, editor_fixtures, editor_head, open_editor, open_link, request, text,
    },
    person_stage::{PersonStage, PERSON},
};

const RECORD_PAGE: &str = "https://www.discogs.com/artist/284731";
const SEARCH_PAGE: &str = "https://www.discogs.com/search/?q=Person%20Name&type=artist";

/// The English text of the editor's fields, whose name comes from `name_source` and whose
/// notice opens `page`.
fn english(name_source: Option<BridgePersonSource>, page: Option<&str>) -> BridgePersonEditText {
    let discogs_page = page.map(|page| page.parse().expect("a valid address"));
    BridgePersonEditText { name_source, discogs_page, ..text("en", "An English bio.") }
}

/// The open editor of a person whose fields show `shown`.
fn editor(shown: BridgePersonEditText, cx: &mut TestAppContext) -> PersonStage {
    let mut fixtures = editor_fixtures();
    fixtures.editor.text.set(request(None), vec![Ok(Some(shown))]);
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);
    stage
}

/// The answer of Discogs' search for the person's name, whose notice opens [`SEARCH_PAGE`].
fn discogs_matches(page: Option<&str>) -> BridgeCatalogSearchState {
    let found = BridgeCatalogArtistMatch {
        record_id: "284731".into(),
        name: "Person Name".into(),
        says: BridgeCatalogSays::Discogs { thumbnail: None },
    };
    BridgeCatalogSearchState::Found {
        matches: vec![found],
        selected_record_id: Some("284731".into()),
        discogs_page: page.map(|page| page.parse().expect("a valid address")),
    }
}

/// The Link sheet of Discogs' matches for a person who links no record there.
fn link_sheet(cx: &mut TestAppContext) -> PersonStage {
    let mut fixtures = editor_fixtures();
    let mut head = editor_head();
    head.linked = Vec::new();
    head.unlinked = vec![BridgeLookupCatalog::Discogs];
    fixtures.head.set(PERSON.into(), vec![Ok(Some(head))]);
    let search = (BridgeLookupCatalog::Discogs, "Person Name".into());
    fixtures.editor.catalog_search.set(search, vec![Ok(discogs_matches(Some(SEARCH_PAGE)))]);
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);
    let link = person_edit_read("person-link-catalog");
    stage.click_within(Role::Button, "Link Discogs…", link, cx);
    stage
}

fn notices(stage: &mut PersonStage) -> usize {
    let notice = bridge_discogs_data_notice();
    stage.words().iter().filter(|word| **word == notice).count()
}

fn press_notice(stage: &mut PersonStage, interaction: &'static str, cx: &mut TestAppContext) {
    let notice = bridge_discogs_data_notice();
    stage.click_within(Role::Link, &notice, person_edit_press(interaction), cx);
}

#[gpui::test]
fn the_fields_notice_opens_the_record_page(cx: &mut TestAppContext) {
    let shown = english(Some(BridgePersonSource::Discogs), Some(RECORD_PAGE));
    let mut stage = editor(shown, cx);
    assert_eq!(notices(&mut stage), 1);

    press_notice(&mut stage, "person-edit-discogs-data-notice", cx);

    assert_eq!(*stage.opened.borrow(), [RECORD_PAGE]);
    assert!(stage.words().iter().any(|word| word == "Other names"), "the editor stays open");
    stage.close();
}

#[gpui::test]
fn a_picked_discogs_bio_brings_the_notice(cx: &mut TestAppContext) {
    let mut fixtures = editor_fixtures();
    let shown = english(None, Some(RECORD_PAGE));
    fixtures.editor.text.set(request(None), vec![Ok(Some(shown))]);
    let mut menus = bio_menus(BridgePersonSource::Discogs, "A bio from Discogs.");
    menus.bio.discogs_page = Some(RECORD_PAGE.parse().expect("a valid address"));
    fixtures.editor.menus.set((PERSON.into(), None), vec![Ok(menus)]);
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);
    assert_eq!(notices(&mut stage), 0);

    let menu = person_edit_read("person-source-menu");
    stage.click_within(Role::Text, "Wikipedia", menu, cx);
    assert_eq!(notices(&mut stage), 1, "the menu ends with the notice");
    let line = person_edit_press("person-source-menu-discogs-data-notice");
    stage.click_within(Role::Text, &bridge_discogs_data_notice(), line, cx);
    assert_eq!(*stage.opened.borrow(), [RECORD_PAGE]);
    assert_eq!(notices(&mut stage), 0, "the menu closed, and no field is Discogs' yet");

    let menu = person_edit_read("person-source-menu");
    stage.click_within(Role::Text, "Wikipedia", menu, cx);
    let pick = person_edit_press("person-source-pick");
    stage.click_within(Role::Text, "A bio from Discogs.", pick, cx);
    assert_eq!(notices(&mut stage), 1, "the notice follows the fields");
    stage.close();
}

#[gpui::test]
fn fields_with_no_discogs_page_have_no_notice(cx: &mut TestAppContext) {
    let mut fixtures = editor_fixtures();
    let menus = bio_menus(BridgePersonSource::Wikipedia, "A bio from Wikipedia.");
    fixtures.editor.menus.set((PERSON.into(), None), vec![Ok(menus)]);
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);
    assert_eq!(notices(&mut stage), 0);

    let menu = person_edit_read("person-source-menu");
    stage.click_within(Role::Text, "Wikipedia", menu, cx);
    assert!(stage.words().iter().any(|word| word == "A bio from Wikipedia."));
    assert_eq!(notices(&mut stage), 0);
    stage.window.shortcut("escape");
    stage.settle(cx);

    open_link(&mut stage, cx);
    assert!(stage.words().iter().any(|word| word == "the test group"));
    assert_eq!(notices(&mut stage), 0);
    stage.close();
}

#[gpui::test]
fn the_link_sheets_notice_opens_the_search_page(cx: &mut TestAppContext) {
    let mut stage = link_sheet(cx);
    assert_eq!(notices(&mut stage), 1);

    press_notice(&mut stage, "person-link-discogs-data-notice", cx);

    assert_eq!(*stage.opened.borrow(), [SEARCH_PAGE]);
    assert!(stage.words().iter().any(|word| word == "Link Discogs"), "the sheet stays open");
    stage.close();
}

#[gpui::test]
fn a_discogs_notice_that_leaves_the_editor_gives_its_keys_to_the_sheet(cx: &mut TestAppContext) {
    let shown = english(Some(BridgePersonSource::Discogs), Some(RECORD_PAGE));
    let mut stage = editor(shown, cx);
    stage.window.activate_accessibility();
    press_notice(&mut stage, "person-edit-discogs-data-notice-before-it-leaves", cx);
    assert_eq!(stage.window.focused_aria()["label"], bridge_discogs_data_notice());

    // Another device gave the person a name of their own.
    stage.people.answer_edit_text(request(None), english(None, Some(RECORD_PAGE)));
    stage.settle(cx);
    assert_eq!(notices(&mut stage), 0);
    stage.window.shortcut("escape");
    stage.settle(cx);
    assert!(!stage.words().iter().any(|word| word == "Other names"), "Escape closes the editor");
    stage.close();
}

#[gpui::test]
fn a_discogs_notice_that_leaves_the_link_sheet_gives_its_keys_to_the_sheet(
    cx: &mut TestAppContext,
) {
    let mut stage = link_sheet(cx);
    stage.window.activate_accessibility();
    press_notice(&mut stage, "person-link-discogs-data-notice-before-it-leaves", cx);
    assert_eq!(stage.window.focused_aria()["label"], bridge_discogs_data_notice());

    let answer = discogs_matches(None);
    stage.people.answer_catalog_search(BridgeLookupCatalog::Discogs, "Person Name", answer);
    stage.settle(cx);
    assert_eq!(notices(&mut stage), 0);
    stage.window.shortcut("escape");
    stage.settle(cx);
    assert!(!stage.words().iter().any(|word| word == "Link Discogs"), "Escape closes the sheet");
    stage.close();
}
