//! What a person's page shows of what the catalogs list for the person.
//!
//! Spec, §2.3, *The catalogs' lists*: the albums and works the library holds come first and the
//! ones it lacks follow them, dimmed, *See all* lists the same items in the same order, and one
//! line above the sections says where the lists are not saved whole.

use bae_gpui_app_host::people_fixtures::work_summary;
use bae_gpui_bae_kit::{
    bridge_discogs_data_notice, BridgeAlbumLayout, BridgeLackedItem, BridgeListedAlbum,
    BridgeListedRows, BridgeListedSection, BridgeListedWork, BridgeListsNotice,
    BridgePeopleListRows, BridgePersonListing, BridgePersonSectionKind,
};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_fake_core::FakePeopleFixtures;
use bae_gpui_services::ui_store::LibraryPage;
use bae_gpui_work_budgets::person_press;
use gpui::TestAppContext;

use super::person_stage::{albums, fixtures, list_key, works_from, PersonStage, PERSON};

const DISCOGS_PAGE: &str = "https://example.com/discogs/284731";

/// The albums of [`listed_fixtures`], in the page's order.
const ALBUM_TITLES: [&str; 4] = ["Album Title 0", "Album Title 1", "Album Title 2", "Lacked Album"];

fn lacked(id: &str, title: &str, year: Option<u32>, credit: Option<&str>) -> BridgeLackedItem {
    BridgeLackedItem {
        id: id.into(),
        title: title.into(),
        year,
        credit: credit.map(Into::into),
        cover_url: None,
    }
}

/// The listing of a page with four albums, one of which the library lacks, of which the page
/// shows the first `albums_shown`, and three works, one of which it lacks.
fn listing_with_notice(
    albums_shown: u64,
    notice: Option<BridgeListsNotice>,
) -> BridgePersonListing {
    let section = |kind, count, shown| BridgeListedSection {
        kind,
        count,
        held: count - 1,
        shown,
        most: shown,
        shows_see_all: count > shown,
        discogs_page: None,
    };
    let sections = vec![
        section(BridgePersonSectionKind::Albums, 4, albums_shown),
        section(BridgePersonSectionKind::Works, 3, 3),
    ];
    BridgePersonListing { sections, notice }
}

/// [`listing_with_notice`] with its rows, whose whole list of albums has Discogs' data notice.
fn listed_fixtures(albums_shown: u64) -> FakePeopleFixtures {
    let mut fixtures = fixtures(Vec::new(), Vec::new());
    for per_row in 1..=12 {
        let listing = listing_with_notice(albums_shown, None);
        let layout = BridgeAlbumLayout::Tiles { per_row };
        fixtures.listings.set((PERSON.into(), layout), vec![Ok(listing)]);
    }
    let BridgePeopleListRows::Albums { rows: held, .. } = albums(3) else {
        unreachable!("albums gives albums")
    };
    let mut rows: Vec<_> =
        held.into_iter().map(|album| BridgeListedAlbum::Held { album }).collect();
    let item = lacked("lacked-album", "Lacked Album", Some(1975), None);
    rows.push(BridgeListedAlbum::Lacked { item });
    let discogs_page = Some(DISCOGS_PAGE.parse().expect("a valid address"));
    let rows = BridgeListedRows::Albums { rows, count: 4, discogs_page };
    fixtures.listed.set(list_key(BridgePersonSectionKind::Albums), vec![Ok(rows)]);

    let BridgePeopleListRows::PersonWorks { rows: credited, .. } = works_from(0, 1) else {
        unreachable!("works_from gives works")
    };
    let mut rows: Vec<_> =
        credited.into_iter().map(|work| BridgeListedWork::Credited { work }).collect();
    let work = work_summary("work-catalogued", "Catalogued Work");
    rows.push(BridgeListedWork::Catalogued { work });
    let item = lacked("lacked-work", "Lacked Work", None, Some("Person Name"));
    rows.push(BridgeListedWork::Lacked { item });
    let rows = BridgeListedRows::Works { rows, shown: 3 };
    fixtures.listed.set(list_key(BridgePersonSectionKind::Works), vec![Ok(rows)]);
    fixtures
}

/// The name of each button, in the order a screen reader reads them.
fn buttons(stage: &mut PersonStage, cx: &TestAppContext) -> Vec<String> {
    stage.window.activate_accessibility();
    stage.settle(cx);
    let aria = stage.window.read_aria().into_iter();
    aria.filter(|aria| aria["role"] == "Button")
        .filter_map(|aria| aria["label"].as_str().map(str::to_owned))
        .collect()
}

/// The titles of [`ALBUM_TITLES`] in the order `buttons` has their tiles.
fn album_order(buttons: &[String]) -> Vec<&'static str> {
    buttons
        .iter()
        .filter_map(|name| ALBUM_TITLES.into_iter().find(|title| name.starts_with(title)))
        .collect()
}

/// Whether the button of the item titled `title` says that the library lacks it.
fn says_not_in_library(buttons: &[String], title: &str) -> bool {
    let button = buttons.iter().find(|name| name.starts_with(title));
    let name = button.unwrap_or_else(|| panic!("no {title} among {buttons:?}"));
    name.ends_with("Not in your library")
}

#[gpui::test]
fn lacked_follow_held(cx: &mut TestAppContext) {
    let mut stage = PersonStage::open(listed_fixtures(4), cx);
    let words = stage.words();
    assert!(words.iter().any(|word| word == "4, 3 in your library"), "{words:?}");
    let buttons = buttons(&mut stage, cx);
    assert_eq!(album_order(&buttons), ALBUM_TITLES);
    assert!(says_not_in_library(&buttons, "Lacked Album"));
    assert!(!says_not_in_library(&buttons, "Album Title 1"));
    assert!(says_not_in_library(&buttons, "Lacked Work"));
    assert!(!says_not_in_library(&buttons, "Catalogued Work"));
    stage.close();
}

#[gpui::test]
fn see_all_lists_the_same_order(cx: &mut TestAppContext) {
    let mut stage = PersonStage::open(listed_fixtures(2), cx);
    stage.press(Role::Link, "See all", cx);
    let buttons = buttons(&mut stage, cx);
    assert_eq!(album_order(&buttons), ALBUM_TITLES);
    assert!(says_not_in_library(&buttons, "Lacked Album"));
    stage.close();
}

#[gpui::test]
fn a_catalogued_work_opens(cx: &mut TestAppContext) {
    let mut stage = PersonStage::open(listed_fixtures(4), cx);
    let buttons = buttons(&mut stage, cx);
    let name = buttons
        .iter()
        .find(|name| name.starts_with("Catalogued Work"))
        .unwrap_or_else(|| panic!("no catalogued work among {buttons:?}"));
    stage.click_within(Role::Button, name, person_press("person-catalogued-work"), cx);
    let shown = stage.browse.ui.read_with(cx, |ui, _| ui.library_pages().last().cloned());
    assert_eq!(shown, Some(LibraryPage::Work("work-catalogued".into())));
    stage.close();
}

/// Checks that the page has the line that starts with `start` while its lists have `notice`, and
/// not while they have none.
fn shows_notice(notice: BridgeListsNotice, start: &str, cx: &mut TestAppContext) {
    let mut stage = PersonStage::open(listed_fixtures(4), cx);
    let says = |stage: &mut PersonStage| stage.words().iter().any(|word| word.starts_with(start));
    assert!(!says(&mut stage));
    stage.people.answer_listing(PERSON, listing_with_notice(4, Some(notice)));
    stage.settle(cx);
    assert!(says(&mut stage), "{:?}", stage.words());
    stage.people.answer_listing(PERSON, listing_with_notice(4, None));
    stage.settle(cx);
    assert!(!says(&mut stage));
    stage.close();
}

mod the_notice_shows {
    use super::*;

    #[gpui::test]
    fn while_bae_fetches_more(cx: &mut TestAppContext) {
        shows_notice(BridgeListsNotice::Fetching, "Fetching more albums and works", cx);
    }

    #[gpui::test]
    fn where_bae_cannot_reach_the_catalogs(cx: &mut TestAppContext) {
        let start = "bae cannot reach MusicBrainz or Discogs";
        shows_notice(BridgeListsNotice::Unreachable, start, cx);
    }

    #[gpui::test]
    fn where_the_catalogs_have_no_record(cx: &mut TestAppContext) {
        let start = "bae has no MusicBrainz or Discogs record";
        shows_notice(BridgeListsNotice::NoRecord, start, cx);
    }
}

/// The person's page shows no album that Discogs named, so it has no notice, and the whole list
/// has it as soon as its rows show.
#[gpui::test]
fn a_whole_list_opened_at_once_has_discogs_notice(cx: &mut TestAppContext) {
    let mut stage = PersonStage::open(listed_fixtures(2), cx);
    let notice = bridge_discogs_data_notice();
    assert!(!stage.words().contains(&notice));
    stage.press(Role::Link, "See all", cx);
    assert_eq!(stage.discogs_notices(), 1, "{:?}", stage.words());
    stage.close();
}
