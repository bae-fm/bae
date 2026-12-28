//! Working in a person's editor, opened from their page over a fake library.

use bae_gpui_bae_kit::{
    text, theme::ThemeSpace, BridgeAskingSources, BridgeCatalogSearchState, BridgeFetchedSource,
    BridgeLookupCatalog, BridgeNameChange, BridgePersonEditTextRequest, BridgePersonHead,
    BridgePersonSource, BridgePersonSourcePictures, BridgePictureSection,
    BridgePictureSectionState, BridgeTextRowState,
};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_work_budgets::{
    person_edit_link, person_edit_picture_kept, person_edit_picture_write, person_edit_press,
    person_edit_read, person_sources_answer,
};
use gpui::{Bounds, Pixels, TestAppContext};

use super::{
    person_edit_stage::{
        bio_menus, discogs_record, editing, editor_fixtures, editor_head, kept_pictures,
        open_editor, open_link, open_picture_menu, person_matches, refusal, refusal_line,
        selected_pictures, text, type_name,
    },
    person_stage::{add_person, box_of, PersonStage, PERSON},
};
use crate::test_strings::strings_in;

fn shows(stage: &mut PersonStage, words: &str) -> bool {
    stage.words().iter().any(|painted| painted == words)
}

/// How many other names the editor lists, each with its *Remove*.
fn names(stage: &mut PersonStage) -> usize {
    stage.words().iter().filter(|word| *word == "Remove").count()
}

/// The picked person was merged into another, so the page shows the survivor, whom *Edit…*
/// edits.
#[gpui::test]
fn edit_opens_the_editor(cx: &mut TestAppContext) {
    let mut fixtures = editor_fixtures();
    let survivor = BridgePersonHead {
        person_id: "person-2".into(),
        name: "Survivor Name".into(),
        ..editor_head()
    };
    fixtures.head.set(PERSON.into(), vec![Ok(Some(survivor))]);
    fixtures.editor.pictures.set("person-2".into(), vec![Ok(kept_pictures(&[("kept-1", true)]))]);
    let asked = BridgePersonEditTextRequest { person_id: "person-2".into(), language: None };
    fixtures.editor.text.set(asked.clone(), vec![Ok(Some(text("en", "An English bio.")))]);
    let mut stage = PersonStage::open(fixtures, cx);

    open_editor(&mut stage, cx);

    let shown = ["Edit", "Survivor Name", "Discogs", "An English bio.", "Wikipedia"];
    for word in shown.into_iter().chain(["Pictures", "Other names", "Linked to"]) {
        assert!(shows(&mut stage, word), "{word} is not in {:?}", stage.words());
    }
    assert_eq!(stage.calls("subscribe_person_edit_text.set_id"), [format!("{asked:?}")]);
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
fn remove_takes_an_other_name_away_and_save_sends_it(cx: &mut TestAppContext) {
    let mut fixtures = editor_fixtures();
    fixtures.editor.edit.set(PERSON.into(), vec![Ok(editor_head())]);
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);

    stage.click_within(Role::Button, "Remove", person_edit_press("person-remove-name"), cx);

    assert_eq!(names(&mut stage), 0);
    stage.press(Role::Button, "Save", cx);
    let edits = stage.people.edits();
    let change = edits[0].name_changes.get("m quill");
    assert!(matches!(change, Some(BridgeNameChange::Remove)), "{change:?}");
    stage.close();
}

#[gpui::test]
fn use_as_main_makes_a_kept_picture_the_main_one(cx: &mut TestAppContext) {
    let mut fixtures = editor_fixtures();
    let pictures = kept_pictures(&[("kept-1", true), ("kept-2", false)]);
    fixtures.editor.pictures.set(PERSON.into(), vec![Ok(pictures)]);
    let key = (PERSON.into(), "kept-2".to_owned());
    fixtures.editor.set_main_picture.set(key.clone(), vec![Ok(())]);
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);
    open_picture_menu(&mut stage, 1, cx);
    let choice = stage.control(Role::Text, "Use as main");

    stage.work.take();
    stage.window.visual.simulate_click(choice, Default::default());
    stage.people.answer_pictures(PERSON, kept_pictures(&[("kept-1", false), ("kept-2", true)]));
    stage.settle(cx);
    person_edit_picture_write("person-picture-use-as-main").check(&stage.work.take()).unwrap();

    assert_eq!(stage.calls("set_main_person_picture"), [format!("{key:?}")]);
    assert_eq!(selected_pictures(&mut stage, cx), [false, true]);
    stage.close();
}

#[gpui::test]
fn remove_takes_a_kept_picture_away(cx: &mut TestAppContext) {
    let mut fixtures = editor_fixtures();
    let pictures = kept_pictures(&[("kept-1", true), ("kept-2", false)]);
    fixtures.editor.pictures.set(PERSON.into(), vec![Ok(pictures)]);
    let key = (PERSON.into(), "kept-1".to_owned());
    fixtures.editor.remove_picture.set(key.clone(), vec![Ok(())]);
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);
    open_picture_menu(&mut stage, 0, cx);

    stage.work.take();
    // The main picture's menu has one line, *Remove*.
    stage.window.click("menu-line-0");
    stage.people.answer_pictures(PERSON, kept_pictures(&[("kept-2", true)]));
    stage.settle(cx);
    person_edit_picture_write("person-picture-remove").check(&stage.work.take()).unwrap();

    assert_eq!(stage.calls("remove_person_picture"), [format!("{key:?}")]);
    assert_eq!(selected_pictures(&mut stage, cx), [true]);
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
    stage.click_within(Role::Radio, "Svenska", person_edit_read("person-language"), cx);
    stage.browse.line.release("subscribe_source_menus");
    stage.settle(cx);

    assert!(shows(&mut stage, "En svensk bio."));
    assert!(!shows(&mut stage, "A bio from before."));
    stage.close();
}

/// The bio menu is opened before the Swedish text has arrived, and lists the Swedish sources once
/// that text does.
#[gpui::test]
fn an_open_menu_asks_the_sources_of_the_language_that_arrives(cx: &mut TestAppContext) {
    let mut fixtures = editor_fixtures();
    let english = bio_menus(BridgePersonSource::Wikipedia, "An English choice.");
    fixtures.editor.menus.set((PERSON.into(), None), vec![Ok(english)]);
    let swedish = bio_menus(BridgePersonSource::Wikipedia, "Ett svenskt val.");
    fixtures.editor.menus.set((PERSON.into(), Some("sv".into())), vec![Ok(swedish)]);
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);

    // The library answers as the screen settles, so these clicks come before the Swedish text.
    let svenska = stage.control(Role::Radio, "Svenska");
    stage.window.visual.simulate_click(svenska, Default::default());
    let pop_up = stage.control(Role::Text, "Wikipedia");
    stage.window.visual.simulate_click(pop_up, Default::default());
    stage.settle(cx);

    assert!(shows(&mut stage, "Ett svenskt val."), "{:?}", stage.words());
    assert!(!shows(&mut stage, "An English choice."), "{:?}", stage.words());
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

/// Whether a menu is open with no line.
fn shows_empty_menu(stage: &mut PersonStage) -> bool {
    let visual = &mut stage.window.visual;
    visual.debug_bounds("menu-face-0").is_some() && visual.debug_bounds("menu-line-0").is_none()
}

/// A person who links no record has no source rows, and the arrow keys move over none.
#[gpui::test]
fn the_arrow_keys_pass_over_a_source_menu_with_no_rows(cx: &mut TestAppContext) {
    let mut fixtures = editor_fixtures();
    let mut menus = bio_menus(BridgePersonSource::Wikipedia, "A bio.");
    menus.bio.rows.clear();
    fixtures.editor.menus.set((PERSON.into(), None), vec![Ok(menus)]);
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);
    stage.press(Role::Text, "Wikipedia", cx);
    assert!(shows_empty_menu(&mut stage));

    for key in ["down", "up"] {
        stage.work.take();
        stage.window.shortcut(key);
        stage.settle(cx);
        person_edit_press("person-source-menu-arrow").check(&stage.work.take()).unwrap();
        assert!(shows_empty_menu(&mut stage), "{key}");
    }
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
        asking: Some(BridgeAskingSources::Named { sources: vec![BridgeFetchedSource::Commons] }),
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
    let line = "Fetching pictures from Wikimedia Commons…";
    let fetching = words.iter().position(|painted| painted == line);
    let fetching = fetching.unwrap_or_else(|| panic!("{line} is not in {words:?}"));
    assert!(needs < fetching, "{words:?}");
    stage.close();
}

const BUSY: &str = "MusicBrainz is busy. Waiting…";

/// While a busy MusicBrainz keeps the sources waiting, an open source menu says so.
#[gpui::test]
fn a_source_menu_says_music_brainz_is_busy(cx: &mut TestAppContext) {
    let menus = |busy| {
        let mut menus = bio_menus(BridgePersonSource::MusicBrainz, "A bio.");
        menus.bio.rows[0].state = BridgeTextRowState::Asking;
        menus.bio.musicbrainz_busy = busy;
        menus
    };
    let mut fixtures = editor_fixtures();
    fixtures.editor.menus.set((PERSON.into(), None), vec![Ok(menus(false))]);
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);
    stage.press(Role::Text, "Wikipedia", cx);
    assert!(!shows(&mut stage, BUSY), "{:?}", stage.words());

    stage.work.take();
    stage.people.answer_source_menus(PERSON, None, menus(true));
    stage.settle(cx);
    person_sources_answer("person-source-menu-busy").check(&stage.work.take()).unwrap();
    assert!(shows(&mut stage, BUSY), "{:?}", stage.words());

    stage.work.take();
    stage.people.answer_source_menus(PERSON, None, menus(false));
    stage.settle(cx);
    person_sources_answer("person-source-menu-free").check(&stage.work.take()).unwrap();
    assert!(!shows(&mut stage, BUSY), "{:?}", stage.words());
    stage.close();
}

/// While a busy MusicBrainz keeps the sources waiting, the pictures sheet's line under its
/// sections says so in place of the sources' names.
#[gpui::test]
fn the_pictures_sheet_says_music_brainz_is_busy(cx: &mut TestAppContext) {
    let pictures = |asking| BridgePersonSourcePictures {
        sections: Vec::new(),
        asking: Some(asking),
        unreachable: None,
    };
    let named = || BridgeAskingSources::Named { sources: vec![BridgeFetchedSource::MusicBrainz] };
    let fetching = "Fetching pictures from MusicBrainz…";
    let mut fixtures = editor_fixtures();
    fixtures.editor.source_pictures.set(PERSON.into(), vec![Ok(pictures(named()))]);
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);
    stage.press(Role::Button, "Browse sources…", cx);
    assert!(shows(&mut stage, fetching), "{:?}", stage.words());

    stage.work.take();
    stage.people.answer_source_pictures(PERSON, pictures(BridgeAskingSources::MusicBrainzBusy));
    stage.settle(cx);
    person_sources_answer("person-pictures-busy").check(&stage.work.take()).unwrap();
    assert!(shows(&mut stage, BUSY), "{:?}", stage.words());
    assert!(!shows(&mut stage, fetching), "{:?}", stage.words());

    stage.work.take();
    stage.people.answer_source_pictures(PERSON, pictures(named()));
    stage.settle(cx);
    person_sources_answer("person-pictures-free").check(&stage.work.take()).unwrap();
    assert!(shows(&mut stage, fetching), "{:?}", stage.words());
    assert!(!shows(&mut stage, BUSY), "{:?}", stage.words());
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
    let press = person_edit_press("person-add-picture");
    stage.click_within(Role::Button, "Add picture", press, cx);
    let answer = stage.chosen.borrow_mut().pop().expect("the dialog is open");
    stage.work.take();
    stage.window.visual.update(|window, cx| answer(Ok(Some(bytes)), window, cx));
    stage.people.answer_pictures(PERSON, kept_pictures(&[("kept-1", true), ("kept-2", false)]));
    stage.settle(cx);
    person_edit_picture_kept().check(&stage.work.take()).unwrap();
    assert_eq!(selected_pictures(&mut stage, cx), [true, false]);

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

#[gpui::test]
fn link_opens_the_catalogs_artists(cx: &mut TestAppContext) {
    let mut stage = PersonStage::open(editor_fixtures(), cx);
    open_editor(&mut stage, cx);

    open_link(&mut stage, cx);

    // The call that opens the read, and the read it answers with.
    let asked = format!("{:?}", (BridgeLookupCatalog::MusicBrainz, "Person Name"));
    assert_eq!(stage.calls("subscribe_catalog_artist_search"), [asked.clone(), asked]);
    for word in ["Link MusicBrainz", "the test group", "mb-1", "the other one", "Cancel"] {
        assert!(shows(&mut stage, word), "{word} is not in {:?}", stage.words());
    }
    stage.close();
}

#[gpui::test]
fn return_in_the_name_field_searches_again(cx: &mut TestAppContext) {
    let mut stage = PersonStage::open(editor_fixtures(), cx);
    open_editor(&mut stage, cx);
    open_link(&mut stage, cx);

    stage.work.take();
    stage.window.shortcut("enter");
    stage.settle(cx);
    person_edit_read("person-link-search").check(&stage.work.take()).unwrap();

    let asked = format!("{:?}", (BridgeLookupCatalog::MusicBrainz, "Person Name"));
    assert_eq!(stage.calls("subscribe_catalog_artist_search"), vec![asked; 4]);
    assert!(stage.calls("link_person_catalog_record").is_empty());
    stage.close();
}

/// The Link sheet opens with the person's name selected, so a name typed there replaces it.
#[gpui::test]
fn a_typed_name_replaces_the_link_sheets_name(cx: &mut TestAppContext) {
    let typed = "Another Name";
    let mut fixtures = editor_fixtures();
    let search = (BridgeLookupCatalog::MusicBrainz, typed.to_owned());
    fixtures.editor.catalog_search.set(search, vec![Ok(person_matches())]);
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);
    open_link(&mut stage, cx);

    stage.window.type_text(typed);
    stage.window.shortcut("enter");
    stage.settle(cx);

    let asked = format!("{:?}", (BridgeLookupCatalog::MusicBrainz, typed));
    assert_eq!(stage.calls("subscribe_catalog_artist_search").last(), Some(&asked));
    stage.close();
}

/// While a busy MusicBrainz keeps the Link sheet's search waiting, the sheet says so in place of
/// its spinner.
#[gpui::test]
fn the_link_sheet_says_music_brainz_is_busy(cx: &mut TestAppContext) {
    let searching = |musicbrainz_busy| BridgeCatalogSearchState::Searching { musicbrainz_busy };
    let name = "Person Name";
    let mut fixtures = editor_fixtures();
    let search = (BridgeLookupCatalog::MusicBrainz, name.to_owned());
    fixtures.editor.catalog_search.set(search, vec![Ok(searching(false))]);
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);
    open_link(&mut stage, cx);

    stage.work.take();
    stage.people.answer_catalog_search(BridgeLookupCatalog::MusicBrainz, name, searching(true));
    stage.settle(cx);
    person_sources_answer("person-link-search-busy").check(&stage.work.take()).unwrap();
    assert!(shows(&mut stage, BUSY), "{:?}", stage.words());

    stage.work.take();
    stage.people.answer_catalog_search(BridgeLookupCatalog::MusicBrainz, name, searching(false));
    stage.settle(cx);
    person_sources_answer("person-link-search-free").check(&stage.work.take()).unwrap();
    assert!(!shows(&mut stage, BUSY), "{:?}", stage.words());
    stage.close();
}

/// While a busy MusicBrainz keeps the sheet's link waiting, the sheet says so under the artists.
#[gpui::test]
fn the_link_sheet_says_music_brainz_is_busy_as_it_links(cx: &mut TestAppContext) {
    let mut fixtures = editor_fixtures();
    let key = (PERSON.into(), BridgeLookupCatalog::MusicBrainz, "mb-1".to_owned());
    let mut linked = editor_head();
    linked.unlinked = Vec::new();
    fixtures.editor.link_record.set(key, vec![Ok(linked)]);
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);
    open_link(&mut stage, cx);
    stage.browse.line.hold("link_person_catalog_record");
    stage.press(Role::Button, "Link", cx);

    stage.work.take();
    stage.people.answer_link_wait(true);
    stage.settle(cx);
    person_sources_answer("person-link-busy").check(&stage.work.take()).unwrap();
    assert!(shows(&mut stage, BUSY), "{:?}", stage.words());

    // Return starts no search beside the running link.
    let searches = stage.calls("subscribe_catalog_artist_search").len();
    stage.window.click("person-link-name");
    stage.window.shortcut("enter");
    stage.settle(cx);
    assert_eq!(stage.calls("subscribe_catalog_artist_search").len(), searches);

    stage.work.take();
    stage.people.answer_link_wait(false);
    stage.settle(cx);
    person_sources_answer("person-link-free").check(&stage.work.take()).unwrap();
    assert!(!shows(&mut stage, BUSY), "{:?}", stage.words());

    stage.browse.line.release("link_person_catalog_record");
    stage.settle(cx);
    assert!(!shows(&mut stage, "Link MusicBrainz"));
    stage.close();
}

#[gpui::test]
fn link_links_the_picked_artist_and_closes(cx: &mut TestAppContext) {
    let mut fixtures = editor_fixtures();
    let key = (PERSON.into(), BridgeLookupCatalog::MusicBrainz, "mb-2".to_owned());
    let mut linked = editor_head();
    linked.unlinked = Vec::new();
    fixtures.editor.link_record.set(key.clone(), vec![Ok(linked)]);
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);
    open_link(&mut stage, cx);
    let pick = person_edit_press("person-link-pick");
    stage.click_within(Role::Button, "Person Name, the other one, mb-2", pick, cx);

    stage.click_within(Role::Button, "Link", person_edit_link(), cx);

    assert_eq!(stage.calls("link_person_catalog_record"), [format!("{key:?}")]);
    assert!(!shows(&mut stage, "Link MusicBrainz"));
    assert!(!shows(&mut stage, "Link MusicBrainz…"));
    assert!(editing(&mut stage));
    stage.close();
}

#[gpui::test]
fn a_link_that_fails_keeps_the_sheet(cx: &mut TestAppContext) {
    let mut fixtures = editor_fixtures();
    let key = (PERSON.into(), BridgeLookupCatalog::MusicBrainz, "mb-1".to_owned());
    fixtures.editor.link_record.set(key, vec![Err(refusal())]);
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);
    open_link(&mut stage, cx);

    stage.press(Role::Button, "Link", cx);

    assert_eq!(stage.take_error(), Some(refusal_line(&stage.strings, cx)));
    stage.settle(cx);
    assert!(shows(&mut stage, "Link MusicBrainz"));
    stage.close();
}

/// The boxes of the editor's Discogs record: its chip, its catalog's name and its number, and
/// of the link to MusicBrainz after it.
struct RecordPlaces {
    chip: Bounds<Pixels>,
    name: Bounds<Pixels>,
    number: Bounds<Pixels>,
    link: Bounds<Pixels>,
}

fn record_places(mut stage: PersonStage, language: &str, cx: &TestAppContext) -> RecordPlaces {
    let strings = strings_in(language);
    stage.press(Role::Popup, &text!(strings, Localizable, "More"), cx);
    stage.press(Role::Text, &text!(strings, Localizable, "Edit…"), cx);
    let chip = box_of(&mut stage.window, Role::Link, "Discogs 284731");
    let texts = stage.window.painted_texts();
    let [name, number] = ["Discogs", "284731"].map(|words| {
        let inside = |(text, bounds): &&(String, Bounds<Pixels>)| {
            text == words && chip.contains(&bounds.center())
        };
        let found = texts.iter().find(inside);
        found.unwrap_or_else(|| panic!("no {words} in the chip among {texts:?}")).1
    });
    let link = text!(strings, Localizable, "Link %@…", "MusicBrainz");
    let link = box_of(&mut stage.window, Role::Button, &link);
    stage.close();
    RecordPlaces { chip, name, number, link }
}

#[gpui::test]
fn a_linked_records_name_is_right_of_its_number_in_hebrew(cx: &mut TestAppContext) {
    let stage = PersonStage::open_in_hebrew(editor_fixtures(), cx);
    let places = record_places(stage, "he", cx);
    assert_eq!(places.chip.right() - places.name.right(), ThemeSpace::FIELD_INSET);
    assert_eq!(places.name.left() - places.number.right(), ThemeSpace::COMPACT);
    assert_eq!(places.chip.left() - places.link.right(), ThemeSpace::RELATED + ThemeSpace::INLINE);
}

#[gpui::test]
fn a_linked_records_name_is_left_of_its_number_in_english(cx: &mut TestAppContext) {
    let stage = PersonStage::open(editor_fixtures(), cx);
    let places = record_places(stage, "en-US", cx);
    assert_eq!(places.name.left() - places.chip.left(), ThemeSpace::FIELD_INSET);
    assert_eq!(places.number.left() - places.name.right(), ThemeSpace::COMPACT);
    assert_eq!(places.link.left() - places.chip.right(), ThemeSpace::RELATED + ThemeSpace::INLINE);
}

#[gpui::test]
fn a_linked_record_opens_its_catalog_page(cx: &mut TestAppContext) {
    let mut stage = PersonStage::open(editor_fixtures(), cx);
    open_editor(&mut stage, cx);

    let press = person_edit_press("person-record-link");
    stage.click_within(Role::Link, "Discogs 284731", press, cx);

    assert_eq!(*stage.opened.borrow(), [discogs_record().url]);
    stage.close();
}
