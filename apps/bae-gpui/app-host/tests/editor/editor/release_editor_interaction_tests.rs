//! What a person does in the release editor's artist field, shown alone over the fake form.

use std::time::Duration;

use bae_gpui_app_host::screen_reader::screen_reader_opens_and_closes;
use bae_gpui_bae_kit::{
    theme::{AccentChoice, ThemeOpacity},
    BridgeCandidateEditField, BridgeCreditPlace, BridgeCredited, BridgeCreditsEdit,
    BridgePersonAssignment, BridgeTrackArtistDisplay,
};
use bae_gpui_bae_kit_services::ReleaseFormChange;
use bae_gpui_fake_core::{FakeImages, FakePeople, FakePeopleFixtures};
use bae_gpui_release_editing::{
    AlbumArtistFieldLook, AlbumArtistFieldWidth, AlbumArtistPlaceholder, GpuiAlbumArtistField,
};
use bae_gpui_work_budgets::{credits_edit, WorkBudget};
use gpui::{point, Background, TestAppContext};

use super::{
    host::{album_credits_of, change_album_people, opening, EditorHost},
    release_editor_interaction_tests_pressing::{sent_field, types_and_commits},
    release_table_fixtures::{assert_focus_order, assert_named_in_order, open_header},
};
use crate::component_window::{dark_theme, ComponentWindow};
use bae_gpui_app_host::credit_fixtures::{
    catalogs_find, field_of, library_finds, picked, suggesting, typed,
};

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
    let shown = shown(&credits);
    open_showing(credits, shown, fixtures).await
}

/// The release's artist field over `credits` as a read found them in `found`, with its picker
/// open.
async fn open_showing(
    credits: Vec<BridgeCredited>,
    found: BridgeTrackArtistDisplay,
    fixtures: FakePeopleFixtures,
) -> ComponentWindow<EditorHost<Field>> {
    let mut form = opening();
    form.album_artists = field_of(&credits);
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
                found,
                look,
                setup.people_services(fixtures, cx),
                setup.stack.clone(),
                setup.album_credits_edit(),
                cx,
            )
        },
        |field, form, _, cx| field.set_shown(shown(&album_credits_of(form)), cx),
    )
    .await;
    window.input.click("album-artist-field");
    window.app.settle().unwrap();
    window
}

fn words(window: &mut ComponentWindow<EditorHost<Field>>) -> Vec<String> {
    window.input.painted_words()
}

pub(super) fn sent(edit: BridgeCreditsEdit) -> String {
    format!("{:?}", ReleaseFormChange::AlbumPeople(edit))
}

/// The credit at `at` among `credits`, as an edit of it names it.
fn place(credits: &[BridgeCredited], at: u32) -> BridgeCreditPlace {
    BridgeCreditPlace { at, artist: credits[at as usize].artist.clone() }
}

/// The field's badge `label` stands on the accent's tint.
fn assert_badge_shows_the_accent(window: &mut ComponentWindow<EditorHost<Field>>, label: &str) {
    let field = window.input.visual.debug_bounds("album-artist-field").expect("the field is drawn");
    // The open picker's rows can say the label too.
    let texts = window.input.painted_texts();
    let (_, badge) = texts
        .iter()
        .find(|(text, bounds)| text == label && bounds.is_contained_within(&field))
        .unwrap_or_else(|| panic!("the field says no {label}: {texts:?}"));
    let tint: Background =
        dark_theme(AccentChoice::Orchid).accent().opacity(ThemeOpacity::TINT).into();
    let (quads, scale) =
        window.input.visual.update(|window, _| (window.painted_quads(), window.scale_factor()));
    let badge = badge.scale(scale);
    assert!(
        quads.iter().any(|quad| quad.background == tint && badge.is_contained_within(&quad.bounds)),
        "{label} stands on no accent tint"
    );
}

#[gpui::test]
async fn one_new_artist_badge_shows_the_accent(_cx: &mut TestAppContext) {
    let mut window = open(vec![typed("Guest One")], FakePeopleFixtures::default()).await;

    assert_badge_shows_the_accent(&mut window, "New");
    window.finish();
}

#[gpui::test]
async fn several_new_artists_badge_shows_the_accent(_cx: &mut TestAppContext) {
    let credits = vec![picked(KEPT[0]), typed(KEPT[1]), typed(ADDED)];
    let mut window = open(credits, FakePeopleFixtures::default()).await;

    assert_badge_shows_the_accent(&mut window, "2 new");
    window.finish();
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
    let removal = BridgeCreditsEdit::Remove { credit: place(&credits(), 2) };
    assert_eq!(window.app.host.line.arguments("release_edit.change"), [sent(removal)]);
    // The search field has the keys again.
    window.input.type_text("a");
    assert!(self::words(&mut window).iter().any(|word| word == "Add “a” as a new person"));
    window.finish();
}

#[gpui::test]
async fn adds_release_artist(_cx: &mut TestAppContext) {
    let mut fixtures = FakePeopleFixtures::default();
    library_finds(&mut fixtures, ADDED, &[]);
    catalogs_find(&mut fixtures, ADDED, &[], None);
    let mut window = open(credits(), fixtures).await;
    search(&mut window, ADDED);

    window.counted(credits_edit("Add a release artist"), |window| window.click("pick-list-add"));

    let words = words(&mut window);
    let line = "Guest One, Guest Two, Guest Three, and Guest Four";
    assert!(words.iter().any(|word| word == line), "{words:?}");
    assert!(words.iter().any(|word| word == "1 new"), "{words:?}");
    let added = BridgeCreditsEdit::Add { credit: typed(ADDED) };
    assert_eq!(window.app.host.line.arguments("release_edit.change"), [sent(added)]);
    window.finish();
}

/// Type `text` into the open picker and let both searches answer.
fn search(window: &mut ComponentWindow<EditorHost<Field>>, text: &str) {
    window.type_keys_then_pass(text, Duration::from_millis(500));
}

/// The dropdown closed, the field names the four artists, and the form took `added` after the
/// three it had.
fn assert_fourth_artist(window: &mut ComponentWindow<EditorHost<Field>>, added: BridgeCredited) {
    assert!(window.input.visual.debug_bounds("popover").is_none());
    let words = words(window);
    let line = "Guest One, Guest Two, Guest Three, and Guest Four";
    assert!(words.iter().any(|word| word == line), "{words:?}");
    let added = BridgeCreditsEdit::Add { credit: added };
    assert_eq!(window.app.host.line.arguments("release_edit.change"), [sent(added)]);
}

#[gpui::test]
async fn credits_a_found_library_person(_cx: &mut TestAppContext) {
    let mut fixtures = FakePeopleFixtures::default();
    library_finds(&mut fixtures, "Guest", &[ADDED]);
    catalogs_find(&mut fixtures, "Guest", &[], None);
    let mut window = open(credits(), fixtures).await;
    search(&mut window, "Guest");

    window.counted(credits_edit("Credit a library person"), |window| {
        window.click("people-found-guest-four")
    });

    assert_fourth_artist(&mut window, picked(ADDED));
    window.finish();
}

#[gpui::test]
async fn credits_a_catalog_person(_cx: &mut TestAppContext) {
    let mut fixtures = FakePeopleFixtures::default();
    library_finds(&mut fixtures, "Guest", &[]);
    catalogs_find(&mut fixtures, "Guest", &[ADDED], None);
    let mut window = open(credits(), fixtures).await;
    search(&mut window, "Guest");

    window.counted(credits_edit("Credit a catalog's person"), |window| {
        window.click("people-catalog-guest-four")
    });

    assert_fourth_artist(&mut window, typed(ADDED));
    window.finish();
}

#[gpui::test]
async fn credits_a_suggested_person_in_place_of_a_new_one(_cx: &mut TestAppContext) {
    let field = suggesting("Mara Quil", "Mara Quill");
    let found = BridgeTrackArtistDisplay::Own { field };
    let mut window =
        open_showing(vec![typed("Mara Quil")], found, FakePeopleFixtures::default()).await;

    window.counted(credits_edit("Credit a suggested person"), |window| {
        window.click("people-suggested-0-mara-quill")
    });

    assert!(window.input.visual.debug_bounds("popover").is_none());
    let words = words(&mut window);
    assert!(words.iter().any(|word| word == "Mara Quill"), "{words:?}");
    assert!(!words.iter().any(|word| word == "New"), "{words:?}");
    let BridgePersonAssignment::Picked { artist, .. } = picked("Mara Quill").artist else {
        panic!("a picked credit is picked");
    };
    let credit = place(&[typed("Mara Quil")], 0);
    let replacement = BridgeCreditsEdit::Replace { credit, artist };
    assert_eq!(window.app.host.line.arguments("release_edit.change"), [sent(replacement)]);
    window.finish();
}

/// A popover shows no more than `GpuiPopover::BODY_HEIGHT`, so the rows over the search of a
/// longer dropdown scroll, and the Add row stays in it.
#[gpui::test]
async fn a_long_picker_keeps_its_add_row(_cx: &mut TestAppContext) {
    let credits: Vec<_> = (1..=10).map(|number| picked(&format!("Guest {number}"))).collect();
    let mut fixtures = FakePeopleFixtures::default();
    library_finds(&mut fixtures, ADDED, &[]);
    catalogs_find(&mut fixtures, ADDED, &[], None);
    let mut window = open(credits.clone(), fixtures).await;
    search(&mut window, ADDED);

    let dropdown = window.input.visual.debug_bounds("popover").expect("the dropdown is open");
    let add = window.input.visual.debug_bounds("pick-list-add").expect("the Add row is drawn");
    assert!(add.bottom() <= dropdown.bottom(), "{add:?} under {dropdown:?}");
    let first = window.input.visual.debug_bounds("people-credit-0-remove").expect("a drawn row");
    window.input.wheel(first.center(), point(0., -100.));
    let last = window.input.visual.debug_bounds("people-credit-9-remove").expect("a drawn row");
    assert!(last.bottom() < add.top(), "{last:?} under {add:?}");
    window.input.click("pick-list-add");
    window.app.settle().unwrap();

    let added = BridgeCreditsEdit::Add { credit: typed(ADDED) };
    assert_eq!(window.app.host.line.arguments("release_edit.change"), [sent(added)]);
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

#[gpui::test]
async fn commits_album_title(_cx: &mut TestAppContext) {
    let mut window = open_header().await;
    let sent = sent_field(BridgeCandidateEditField::AlbumTitle, "Harbor Lights");
    types_and_commits(&mut window, "album-title", "Harbor Lights", sent);
    window.finish();
}

#[gpui::test]
async fn the_header_names_its_controls_in_the_boards_order(_cx: &mut TestAppContext) {
    let mut window = open_header().await;
    window.input.activate_accessibility();
    window.app.settle().unwrap();

    let identity =
        [("TextInput", "Album title"), ("Button", "Album artist"), ("TextInput", "Album year")];
    let fields = [("TextInput", "Year"), ("SpinButton", "Number of CD")];
    let expected: Vec<_> = identity.into_iter().chain(fields).collect();
    assert_named_in_order(&mut window, &expected);
    assert_focus_order(&mut window, &expected);
    window.finish();
}

#[gpui::test]
async fn a_screen_reader_opens_and_closes_the_album_artist_picker(_cx: &mut TestAppContext) {
    let mut window = open(vec![typed("Guest One")], FakePeopleFixtures::default()).await;
    window.input.shortcut("escape");
    window.app.settle().unwrap();

    screen_reader_opens_and_closes(&mut window.app, &mut window.input, "album-artist-field");
    window.finish();
}
