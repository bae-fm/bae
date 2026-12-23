//! What a person does in the release editor's artist field, shown alone over the fake form.

use std::time::Duration;

use bae_gpui_bae_kit::{BridgeCredited, BridgeTrackArtistDisplay};
use bae_gpui_bae_kit_services::{ReleaseEditForm, ReleaseFormChange};
use bae_gpui_fake_core::{FakeImages, FakePeople, FakePeopleFixtures};
use bae_gpui_release_editing::{
    AlbumArtistFieldLook, AlbumArtistFieldWidth, AlbumArtistPlaceholder, GpuiAlbumArtistField,
};
use bae_gpui_work_budgets::{credits_edit, WorkBudget};
use gpui::{point, TestAppContext};

use super::{
    host::{change_album_people, opening, EditorHost},
    people_fixtures::{catalogs_find, field_of, library_finds, picked, typed},
};
use crate::component_window::ComponentWindow;

type Field = GpuiAlbumArtistField<FakePeople, FakeImages>;

const KEPT: [&str; 2] = ["Guest One", "Guest Two"];
const REMOVED: &str = "Guest Three";
const ADDED: &str = "Guest Four";

fn shown(credits: &[BridgeCredited]) -> BridgeTrackArtistDisplay {
    match field_of(credits) {
        Some(field) => BridgeTrackArtistDisplay::Own { field },
        None => BridgeTrackArtistDisplay::Empty,
    }
}

fn credits() -> Vec<BridgeCredited> {
    [KEPT[0], KEPT[1], REMOVED].map(picked).into()
}

/// The release's artist field over `credits`, with its picker open.
async fn open(
    credits: Vec<BridgeCredited>,
    fixtures: FakePeopleFixtures,
) -> ComponentWindow<EditorHost<Field>> {
    let mut form = opening();
    form.values.album_person_assignments = credits;
    let mut window = EditorHost::open(
        form,
        change_album_people,
        move |setup, _, cx| {
            let look = AlbumArtistFieldLook {
                placeholder: AlbumArtistPlaceholder::AlbumArtist,
                width: AlbumArtistFieldWidth::Value,
                secondary: true,
            };
            GpuiAlbumArtistField::new(
                shown(&setup.values.album_person_assignments),
                look,
                setup.people_services(fixtures, cx),
                setup.stack.clone(),
                setup.album_credits_edit(),
                cx,
            )
        },
        |field, form, _, cx| field.set_shown(shown(&form.edit().album_person_assignments), cx),
    )
    .await;
    window.input.click("album-artist-field");
    window.app.settle().unwrap();
    window
}

fn words(window: &mut ComponentWindow<EditorHost<Field>>) -> Vec<String> {
    window.input.painted_words()
}

/// The arguments of each change the form took, and whether it was saved.
fn calls(window: &ComponentWindow<EditorHost<Field>>, name: &str) -> Vec<String> {
    let calls = window.app.host.line.calls().into_iter();
    calls.filter(|call| call.name == name).map(|call| call.arguments).collect()
}

fn sent(credits: Vec<BridgeCredited>) -> String {
    format!("{:?}", ReleaseFormChange::AlbumPeople(credits))
}

#[gpui::test]
async fn removes_release_artist(_cx: &mut TestAppContext) {
    let mut window = open(credits(), FakePeopleFixtures::default()).await;
    assert!(words(&mut window).iter().any(|word| word == REMOVED));

    window.counted(credits_edit("Remove a release artist"), |window| {
        window.click("people-credit-2-remove")
    });

    // The field's line and the dropdown's rows.
    let words = words(&mut window);
    assert!(!words.iter().any(|word| word.contains(REMOVED)), "{words:?}");
    for name in KEPT {
        assert!(words.iter().any(|word| word == name), "{words:?}");
    }
    assert!(words.iter().any(|word| word == "Guest One and Guest Two"), "{words:?}");
    assert_eq!(calls(&window, "release_edit.change"), [sent(KEPT.map(picked).into())]);
    // The search field has the keys again.
    window.input.type_text("a");
    assert!(self::words(&mut window).iter().any(|word| word == "Add “a” as a new person"));
    window.finish();
}

#[gpui::test]
async fn adds_release_artist(_cx: &mut TestAppContext) {
    let mut fixtures = FakePeopleFixtures::default();
    library_finds(&mut fixtures, ADDED, &[]);
    catalogs_find(&mut fixtures, ADDED, &[], Vec::new());
    let mut window = open(credits(), fixtures).await;
    for character in ADDED.chars() {
        window.input.type_text(&character.to_string());
    }
    window.app.cx.executor().advance_clock(Duration::from_millis(500));
    window.app.settle().unwrap();

    window.counted(credits_edit("Add a release artist"), |window| window.click("pick-list-add"));

    let words = words(&mut window);
    let line = "Guest One, Guest Two, Guest Three, and Guest Four";
    assert!(words.iter().any(|word| word == line), "{words:?}");
    assert!(words.iter().any(|word| word == "1 new"), "{words:?}");
    let added = credits().into_iter().chain([typed(ADDED)]).collect();
    assert_eq!(calls(&window, "release_edit.change"), [sent(added)]);
    assert!(calls(&window, "save_release_edit").is_empty());
    window.finish();
}

/// A popover shows no more than `GpuiPopover::BODY_HEIGHT`, so the rows over the search of a
/// longer dropdown scroll, and the Add row stays in it.
#[gpui::test]
async fn a_long_picker_keeps_its_add_row(_cx: &mut TestAppContext) {
    let credits: Vec<_> = (1..=10).map(|number| picked(&format!("Guest {number}"))).collect();
    let mut fixtures = FakePeopleFixtures::default();
    library_finds(&mut fixtures, ADDED, &[]);
    catalogs_find(&mut fixtures, ADDED, &[], Vec::new());
    let mut window = open(credits.clone(), fixtures).await;
    for character in ADDED.chars() {
        window.input.type_text(&character.to_string());
    }
    window.app.cx.executor().advance_clock(Duration::from_millis(500));
    window.app.settle().unwrap();

    let dropdown = window.input.visual.debug_bounds("popover").expect("the dropdown is open");
    let add = window.input.visual.debug_bounds("pick-list-add").expect("the Add row is drawn");
    assert!(add.bottom() <= dropdown.bottom(), "{add:?} under {dropdown:?}");
    let first = window.input.visual.debug_bounds("people-credit-0-remove").expect("a drawn row");
    window.input.wheel(first.center(), point(0., -100.));
    let last = window.input.visual.debug_bounds("people-credit-9-remove").expect("a drawn row");
    assert!(last.bottom() < add.top(), "{last:?} under {add:?}");
    window.input.click("pick-list-add");
    window.app.settle().unwrap();

    let added = credits.into_iter().chain([typed(ADDED)]).collect();
    assert_eq!(calls(&window, "release_edit.change"), [sent(added)]);
    window.finish();
}

#[gpui::test]
async fn the_field_and_its_picker_name_their_controls(_cx: &mut TestAppContext) {
    let mut window = open(vec![picked("Mara Quill")], FakePeopleFixtures::default()).await;
    window.input.activate_accessibility();
    window.counted(WorkBudget::discrete("Read the accessibility tree"), |_| {});

    let read = window.input.read_in_order();
    let named: Vec<_> = read
        .iter()
        .filter_map(|node| {
            let aria = &node["aria"];
            Some((aria["role"].as_str()?, aria["label"].as_str()?))
        })
        .collect();
    let at = |role, label| {
        named.iter().position(|named| *named == (role, label)).unwrap_or_else(|| {
            panic!("no {role} named {label} among {named:?}");
        })
    };
    let field = at("Button", "Mara Quill");
    let remove = at("Button", "Remove Mara Quill");
    assert!(field < remove, "{named:?}");
    at("TextInput", "Person");
    window.finish();
}
