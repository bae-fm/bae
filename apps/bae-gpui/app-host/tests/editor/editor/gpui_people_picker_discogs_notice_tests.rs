//! Discogs' data notice in the artist dropdown, which the release's artist field opens.

use std::{cell::OnceCell, cell::RefCell, rc::Rc, sync::Arc, time::Duration};

use bae_gpui_app_host::credit_fixtures::{catalogs_answer, field_of, typed};
use bae_gpui_bae_kit::{
    bridge_discogs_data_notice, BridgeCatalogPeopleState, BridgeCredited, BridgeCreditsEdit,
    BridgeTrackArtistDisplay,
};
use bae_gpui_components::OpenWebPage;
use bae_gpui_fake_core::{FakeImages, FakePeople, FakePeopleFixtures};
use bae_gpui_release_editing::{
    AlbumArtistFieldLook, AlbumArtistFieldWidth, AlbumArtistPlaceholder, GpuiAlbumArtistField,
};
use bae_gpui_work_budgets::{credits_edit, WorkBudget};
use gpui::TestAppContext;

use super::{
    host::{album_credits_of, change_album_people, opening, EditorHost},
    release_editor_interaction_tests::sent,
};
use crate::component_window::ComponentWindow;

type Field = GpuiAlbumArtistField<FakePeople, FakeImages>;

const SEARCH_PAGE: &str = "https://www.discogs.com/search/?q=Mara&type=artist";

struct Dropdown {
    window: ComponentWindow<EditorHost<Field>>,
    /// The addresses of the pages the dropdown opened.
    opened: Rc<RefCell<Vec<String>>>,
    /// The fake core the dropdown reads people from.
    people: Arc<FakePeople>,
}

/// The catalogs' answer of one person, with `page` as the page of their Discogs data notice.
fn found(page: Option<&str>) -> BridgeCatalogPeopleState {
    let mut answer = catalogs_answer(&["Mara Quell"], None);
    let BridgeCatalogPeopleState::Answered { discogs_page, .. } = &mut answer else {
        unreachable!("the catalogs answered")
    };
    *discogs_page = page.map(|page| page.parse().expect("a valid address"));
    answer
}

fn shown(credits: &[BridgeCredited]) -> BridgeTrackArtistDisplay {
    match field_of(credits) {
        Some(field) => BridgeTrackArtistDisplay::Own { field },
        None => BridgeTrackArtistDisplay::Empty,
    }
}

/// The dropdown once it lists the catalogs' person for the typed name, with `page` as the page
/// of their answer's notice.
async fn typed_artist(page: Option<&str>) -> Dropdown {
    let mut fixtures = FakePeopleFixtures::default();
    fixtures.editor.catalog_people.set("Mara".into(), vec![Ok(found(page))]);
    let opened: Rc<RefCell<Vec<String>>> = Rc::default();
    let record = opened.clone();
    let core = Rc::new(OnceCell::new());
    let kept = core.clone();
    let mut window = EditorHost::open(
        opening(),
        change_album_people,
        move |setup, _, cx| {
            let look = AlbumArtistFieldLook {
                placeholder: AlbumArtistPlaceholder::AlbumArtist,
                width: AlbumArtistFieldWidth::Value,
                secondary: true,
            };
            let open: OpenWebPage =
                Rc::new(move |page, _, _| record.borrow_mut().push(page.to_string()));
            let (services, people) = setup.people_services_keeping(fixtures, open, cx);
            assert!(kept.set(people).is_ok(), "the window builds its part once");
            let field = shown(&[typed("Guest One")]);
            let edit = setup.album_credits_edit();
            GpuiAlbumArtistField::new(field, look, services, setup.stack.clone(), edit, cx)
        },
        |field, form, _, cx| field.set_shown(shown(&album_credits_of(form)), cx),
    )
    .await;
    window.input.click("album-artist-field");
    window.app.settle().unwrap();
    window.type_keys_then_pass("Mara", Duration::from_millis(500));
    let people = core.get().expect("the window built the field").clone();
    Dropdown { window, opened, people }
}

fn notices(dropdown: &mut Dropdown) -> usize {
    dropdown.window.times_painted(&bridge_discogs_data_notice())
}

fn press_notice(dropdown: &mut Dropdown, interaction: &'static str) {
    let budget = WorkBudget::discrete(interaction)
        .allow_draws(2, "GPUI draws the press and the release of the link");
    dropdown.window.counted(budget, |window| window.click("people-catalogs-discogs-data-notice"));
}

#[gpui::test]
async fn the_discogs_notice_opens_the_search_page(_cx: &mut TestAppContext) {
    let mut dropdown = typed_artist(Some(SEARCH_PAGE)).await;
    assert_eq!(notices(&mut dropdown), 1);

    press_notice(&mut dropdown, "Open the dropdown's Discogs search page");

    assert_eq!(*dropdown.opened.borrow(), [SEARCH_PAGE]);
    assert!(dropdown.window.shows("popover"), "the notice is no choice of the list");
    assert!(dropdown.window.app.host.line.arguments("release_edit.change").is_empty());
    dropdown.window.finish();
}

#[gpui::test]
async fn people_with_no_discogs_page_have_no_notice(_cx: &mut TestAppContext) {
    let mut dropdown = typed_artist(None).await;

    assert!(dropdown.window.paints("Mara Quell"));
    assert_eq!(notices(&mut dropdown), 0);
    dropdown.window.finish();
}

/// The notice is no choice of the list: Return after an arrow key adds the typed name.
#[gpui::test]
async fn the_arrow_keys_pass_over_the_notice(_cx: &mut TestAppContext) {
    let mut dropdown = typed_artist(Some(SEARCH_PAGE)).await;

    let budget = credits_edit("Add a release artist");
    dropdown.window.counted(budget, |window| window.shortcut("down enter"));

    assert!(!dropdown.window.shows("popover"));
    assert!(dropdown.opened.borrow().is_empty());
    let added = BridgeCreditsEdit::Add { credit: typed("Mara") };
    let edits = dropdown.window.app.host.line.arguments("release_edit.change");
    assert_eq!(edits, [sent(added)]);
    dropdown.window.finish();
}

#[gpui::test]
async fn a_discogs_notice_that_leaves_the_dropdown_leaves_its_keys_in_it(_cx: &mut TestAppContext) {
    let mut dropdown = typed_artist(Some(SEARCH_PAGE)).await;
    dropdown.window.input.activate_accessibility();
    press_notice(&mut dropdown, "Open the search page before the notice leaves");
    assert_eq!(dropdown.window.input.focused_aria()["label"], bridge_discogs_data_notice());

    // The catalogs no longer list a person Discogs found.
    dropdown.people.answer_catalog_people("Mara", found(None));
    dropdown.window.app.settle().unwrap();
    assert_eq!(notices(&mut dropdown), 0);

    // Escape closes the dropdown, so it still has the keys.
    dropdown.window.input.shortcut("escape");
    dropdown.window.app.settle().unwrap();
    assert!(!dropdown.window.shows("popover"));
    dropdown.window.finish();
}
