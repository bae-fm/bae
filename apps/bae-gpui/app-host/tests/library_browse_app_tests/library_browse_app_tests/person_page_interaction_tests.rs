use std::time::Duration;

use bae_gpui_bae_kit::{
    bridge_words::Title,
    strings::LocalePreferences,
    text,
    theme::{ThemeRadius, ThemeSpace},
    BridgeError, BridgeErrorCategory, BridgeLinkSite, BridgeListedRows, BridgeListedSection,
    BridgeListsNotice, BridgeMembershipDiscogsPages, BridgePeopleListCount, BridgePeopleListRows,
    BridgePersonBio, BridgePersonListing, BridgePersonMember, BridgePersonSectionKind,
    BridgePersonShownText, BridgePersonSource, BridgePersonWork, BridgeWebLink,
};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_fake_core::{FakePeople, FakePeopleFixtures, WholeRows};
use bae_gpui_library_browse::GpuiLibraryPage;
use bae_gpui_services::ui_store::LibraryPage;
use bae_gpui_work_budgets::{
    person_press, person_renamed, person_row_leaves_preview, person_rows_arrive,
    person_rows_reach_kept_row, person_scroll, person_section_gains_row, person_section_leaves,
    person_see_all,
};
use gpui::{point, px, Bounds, Pixels, ScrollDelta, ScrollEvent, TestAppContext};

use crate::test_strings::strings_in;

use super::person_stage::{
    add_person, albums, below, box_of, credited_works, fixtures, head, held_works, list_key,
    listing, members_below, section, showing, works, works_from, PersonStage, PERSON, WIDTH,
};

const OTHER: &str = "person-2";

/// The reads of a person with ten albums, four of them shown.
fn albums_fixtures() -> FakePeopleFixtures {
    let kind = BridgePersonSectionKind::Albums;
    let mut fixtures = fixtures(vec![section(kind.clone(), 10, 4)], Vec::new());
    fixtures.set_section_list(PERSON, &kind, vec![Ok(albums(10))]);
    fixtures
}

/// The page of [`albums_fixtures`].
fn albums_stage(cx: &mut TestAppContext) -> PersonStage {
    PersonStage::open(albums_fixtures(), cx)
}

/// The boxes of the page's menu, and of the albums heading's title and count.
struct Places {
    menu: Bounds<Pixels>,
    title: Bounds<Pixels>,
    count: Bounds<Pixels>,
}

fn places(mut stage: PersonStage, language: &str) -> Places {
    let strings = strings_in(language);
    let menu = box_of(&mut stage.window, Role::Popup, &text!(strings, Localizable, "More"));
    let painted = stage.window.painted_elements();
    let albums = BridgePersonSectionKind::Albums;
    let [title, count] = [&*albums.title(&strings), "10"].map(|words| {
        let found = painted.iter().find(|(role, text, _)| *role == Role::Text && text == words);
        found.unwrap_or_else(|| panic!("no {words} among {painted:?}")).2
    });
    stage.close();
    Places { menu, title, count }
}

#[gpui::test]
fn a_persons_options_are_at_the_sidebars_left_edge_in_hebrew(cx: &mut TestAppContext) {
    let places = places(PersonStage::open_in_hebrew(albums_fixtures(), cx), "he");
    assert_eq!(places.menu.left(), ThemeSpace::SECTION + GpuiLibraryPage::INSET);
}

#[gpui::test]
fn the_lists_count_is_left_of_its_title_in_hebrew(cx: &mut TestAppContext) {
    let places = places(PersonStage::open_in_hebrew(albums_fixtures(), cx), "he");
    assert_eq!(places.title.left() - places.count.right(), ThemeSpace::RELATED);
}

#[gpui::test]
fn a_persons_options_and_the_lists_count_are_on_the_right_in_english(cx: &mut TestAppContext) {
    let places = places(albums_stage(cx), "en-US");
    assert_eq!(places.menu.right(), WIDTH - ThemeSpace::SECTION - GpuiLibraryPage::INSET);
    assert_eq!(places.count.left() - places.title.right(), ThemeSpace::RELATED);
}

#[gpui::test]
fn see_all_shows_the_whole_list(cx: &mut TestAppContext) {
    let mut stage = albums_stage(cx);
    let lists = stage.calls("subscribe_person_listing_view").len();
    stage.click_within(Role::Link, "See all", person_see_all("person-see-all"), cx);
    let words = stage.words();
    for word in ["Albums", "Person Name", "Album Title 4"] {
        assert!(words.iter().any(|painted| painted == word), "{word} is not in {words:?}");
    }
    assert!(!words.iter().any(|painted| painted == "See all"), "{words:?}");
    // The preview's list moves to the whole view.
    assert_eq!(stage.calls("subscribe_person_listing_view").len(), lists);
    stage.close();
}

#[gpui::test]
fn back_from_see_all_shows_the_page(cx: &mut TestAppContext) {
    let mut stage = albums_stage(cx);
    stage.press(Role::Link, "See all", cx);
    stage.work.take();
    stage.window.click("library-back");
    stage.settle(cx);
    let budget = person_see_all("person-see-all-back");
    budget.check(&stage.work.take()).unwrap();
    assert!(stage.words().iter().any(|word| word == "See all"));
    stage.close();
}

#[gpui::test]
fn new_name_shows_over_the_whole_list(cx: &mut TestAppContext) {
    let mut stage = albums_stage(cx);
    stage.press(Role::Link, "See all", cx);
    stage.work.take();
    // The page's read of the person and Back's both hear the new name.
    let renamed = head(PERSON, "New Name");
    stage.people.answer_head(renamed.clone());
    stage.browse.handle.people().answer_head(renamed);
    stage.settle(cx);
    person_renamed().check(&stage.work.take()).unwrap();
    assert!(named(&mut stage, "New Name"));
    assert!(!named(&mut stage, "Person Name"));
    stage.control(Role::Button, "Back to New Name");
    stage.close();
}

fn named(stage: &mut PersonStage, name: &str) -> bool {
    stage.words().iter().any(|word| word == name)
}

/// The answers of a person the page has left change nothing.
#[gpui::test]
fn a_late_head_of_the_person_before_shows_nothing(cx: &mut TestAppContext) {
    let mut fixtures = fixtures(Vec::new(), Vec::new());
    add_person(&mut fixtures, OTHER, "Second Name", Vec::new(), Vec::new());
    add_person(&mut fixtures, "person-3", "Third Name", Vec::new(), Vec::new());
    let mut stage = PersonStage::open(fixtures, cx);
    stage.page.update(cx, |page, cx| page.show(OTHER.into(), cx));
    stage.page.update(cx, |page, cx| page.show("person-3".into(), cx));
    stage.settle(cx);
    assert!(named(&mut stage, "Third Name"));
    assert!(!named(&mut stage, "Second Name"));
    stage.close();
}

/// The page's menu leaves with the person, so a choice made on it asks for nothing.
#[gpui::test]
fn a_menu_over_a_person_who_disappeared_asks_nothing(cx: &mut TestAppContext) {
    let mut stage = PersonStage::open(fixtures(Vec::new(), Vec::new()), cx);
    stage.press(Role::Popup, "More", cx);
    stage.people.remove_person(PERSON);
    stage.settle(cx);
    assert!(!named(&mut stage, "Person Name"));
    let calls = stage.browse.line.calls().len();
    stage.press(Role::Text, "Edit…", cx);
    assert!(!named(&mut stage, "Other names"));
    assert_eq!(stage.browse.line.calls().len(), calls);
    stage.close();
}

fn link(url: &str, site: BridgeLinkSite, opens_at_once: bool) -> BridgeWebLink {
    BridgeWebLink { url: url.into(), site, opens_at_once }
}

#[gpui::test]
fn a_link_to_another_site_asks_first(cx: &mut TestAppContext) {
    let url = "https://example.invalid/band";
    let links = vec![link(url, BridgeLinkSite::Bandcamp, false)];
    let mut stage = PersonStage::open(fixtures(Vec::new(), links), cx);
    let link = (Role::Link, "Bandcamp");
    press_within_budget(&mut stage, link, "person-link-ask", cx);
    press_within_budget(&mut stage, (Role::Button, "Cancel"), "person-link-cancel", cx);
    assert!(stage.opened.borrow().is_empty());
    press_within_budget(&mut stage, link, "person-link-ask-again", cx);
    stage.window.activate_accessibility();
    stage.settle(cx);
    assert_eq!(
        stage.window.alert_message().as_deref(),
        Some("The link goes to https://example.invalid/band")
    );
    press_within_budget(&mut stage, (Role::Button, "Open"), "person-link-open", cx);
    assert_eq!(*stage.opened.borrow(), [url]);
    stage.close();
}

#[gpui::test]
fn a_link_the_browser_does_not_open_says_so(cx: &mut TestAppContext) {
    let url = "https://example.invalid/article";
    let links = vec![link(url, BridgeLinkSite::Wikipedia, true)];
    let mut stage = PersonStage::open(fixtures(Vec::new(), links), cx);
    stage.refuses.set(true);
    let link = (Role::Link, "Wikipedia");
    press_within_budget(&mut stage, link, "person-link-refused", cx);
    assert_eq!(*stage.opened.borrow(), [url]);
    assert!(named(&mut stage, "Could not open the link."));
    assert_eq!(stage.take_error(), None);
    stage.refuses.set(false);
    press_within_budget(&mut stage, link, "person-link-again", cx);
    assert!(!named(&mut stage, "Could not open the link."));
    stage.close();
}

/// The browser opens each link the person pressed, the next press and the next page included.
#[gpui::test]
fn a_link_still_opens_after_the_page_moves_on(cx: &mut TestAppContext) {
    let urls = ["https://example.invalid/article", "https://example.invalid/band"];
    let links = vec![
        link(urls[0], BridgeLinkSite::Wikipedia, true),
        link(urls[1], BridgeLinkSite::Bandcamp, true),
    ];
    let mut fixtures = fixtures(Vec::new(), links);
    add_person(&mut fixtures, OTHER, "Second Name", Vec::new(), Vec::new());
    let mut stage = PersonStage::open(fixtures, cx);
    let start = Duration::from_secs(1);
    stage.takes.set(start);
    press_within_budget(&mut stage, (Role::Link, "Wikipedia"), "person-link-first", cx);
    press_within_budget(&mut stage, (Role::Link, "Bandcamp"), "person-link-second", cx);
    stage.page.update(cx, |page, cx| page.show(OTHER.into(), cx));
    stage.settle(cx);
    cx.executor().advance_clock(start);
    cx.run_until_parked();
    // The two starts end together, in either order.
    let mut opened = stage.opened.borrow().clone();
    opened.sort();
    assert_eq!(opened, urls);
    stage.close();
}

/// A link the browser does not open after the person left the page says so in the window's
/// alert.
#[gpui::test]
fn a_link_that_fails_after_the_page_moved_on_says_so(cx: &mut TestAppContext) {
    let links = vec![link("https://example.invalid/article", BridgeLinkSite::Wikipedia, true)];
    let mut fixtures = fixtures(Vec::new(), links);
    add_person(&mut fixtures, OTHER, "Second Name", Vec::new(), Vec::new());
    let mut stage = PersonStage::open(fixtures, cx);
    let start = Duration::from_secs(1);
    stage.takes.set(start);
    stage.refuses.set(true);
    press_within_budget(&mut stage, (Role::Link, "Wikipedia"), "person-link-leaving", cx);
    stage.page.update(cx, |page, cx| page.show(OTHER.into(), cx));
    stage.settle(cx);
    cx.executor().advance_clock(start);
    cx.run_until_parked();
    assert_eq!(stage.take_error().as_deref(), Some("Could not open the link."));
    stage.close();
}

/// A link the browser does not open while *See all* fills the card says so in the window's
/// alert, and under the link once the page is back.
#[gpui::test]
fn a_link_that_fails_under_see_all_says_so(cx: &mut TestAppContext) {
    let kind = BridgePersonSectionKind::Albums;
    let links = vec![link("https://example.invalid/article", BridgeLinkSite::Wikipedia, true)];
    let mut fixtures = fixtures(vec![section(kind.clone(), 10, 4)], links);
    fixtures.set_section_list(PERSON, &kind, vec![Ok(albums(10))]);
    let mut stage = PersonStage::open(fixtures, cx);
    let start = Duration::from_secs(1);
    stage.takes.set(start);
    stage.refuses.set(true);
    stage.press(Role::Link, "Wikipedia", cx);
    stage.press(Role::Link, "See all", cx);
    cx.executor().advance_clock(start);
    stage.settle(cx);
    assert_eq!(stage.take_error().as_deref(), Some("Could not open the link."));
    stage.window.click("library-back");
    stage.settle(cx);
    assert!(named(&mut stage, "Could not open the link."));
    stage.close();
}

/// The heading of the section under the card's top stays there, inside the card's rounded
/// corner, and the keyboard comes to it before the rows that scroll under it.
#[gpui::test]
fn a_heading_held_after_a_jump_comes_before_its_rows(cx: &mut TestAppContext) {
    let kind = BridgePersonSectionKind::Works;
    let mut fixtures = fixtures(vec![section(kind.clone(), 30, 20)], Vec::new());
    fixtures.set_section_list(PERSON, &kind, vec![Ok(works(30, 20, false))]);
    let mut stage = PersonStage::open(fixtures, cx);
    let natural = stage.control(Role::Text, "Works");
    stage.work.take();
    stage.window.wheel(point(px(400.), px(400.)), point(0., -20.));
    stage.settle(cx);
    person_scroll(1).check(&stage.work.take()).unwrap();
    let held = stage.control(Role::Text, "Works");
    let see_all = stage.control(Role::Link, "See all");
    assert!(held.y < natural.y, "{held:?} {natural:?}");
    assert!(see_all.y > held.y - px(8.), "{see_all:?} {held:?}");
    held_surface_rounds_the_card_corner(&mut stage);
    stage.window.activate_accessibility();
    stage.settle(cx);
    stage.window.shortcut("tab tab tab");
    stage.settle(cx);
    assert_eq!(stage.window.focused_aria()["label"], "See all");
    stage.close();
}

/// The next section's heading pushes the held one until its surface is shorter than twice the
/// card's corner, and the surface still rounds the whole corner.
#[gpui::test]
fn a_heading_that_the_next_one_pushes_stays_inside_the_cards_corner(cx: &mut TestAppContext) {
    let works_kind = BridgePersonSectionKind::Works;
    let albums_kind = BridgePersonSectionKind::Albums;
    let sections = vec![section(works_kind.clone(), 3, 3), section(albums_kind.clone(), 40, 40)];
    let mut fixtures = fixtures(sections, Vec::new());
    fixtures.set_section_list(PERSON, &works_kind, vec![Ok(works(3, 3, false))]);
    fixtures.set_section_list(PERSON, &albums_kind, vec![Ok(albums(40))]);
    let mut stage = PersonStage::open(fixtures, cx);
    stage.window.wheel(point(px(400.), px(400.)), point(0., -12.));
    stage.settle(cx);
    let held = stage.control(Role::Text, "Works");
    let next = stage.control(Role::Text, "Albums");
    let surface = held_surface_rounds_the_card_corner(&mut stage);
    // The held heading's text is the card's inset further below the card's top than a heading's
    // text is below the top of its row, so this scroll brings the next heading's row to `pushed`
    // below the card's top.
    let pushed = ThemeRadius::PANEL * 1.5;
    let by = next.y - held.y + GpuiLibraryPage::INSET - pushed;
    stage.work.take();
    stage.window.visual.simulate_event(ScrollEvent {
        position: point(px(400.), px(400.)),
        delta: ScrollDelta::Pixels(point(px(0.), -by)),
        ..Default::default()
    });
    stage.settle(cx);
    // The last row of Works and the first rows of Albums show.
    person_scroll(2).check(&stage.work.take()).unwrap();
    let pushed_surface = held_surface_rounds_the_card_corner(&mut stage);
    assert_eq!(pushed_surface.origin, surface.origin);
    assert!(pushed_surface.size.height < ThemeRadius::PANEL * 2., "{pushed_surface:?}");
    assert!(stage.control(Role::Text, "Works").y < held.y);
    stage.close();
}

/// Checks that the held heading's surface paints the card's rounded corner, down to the
/// surface's own height, and answers the surface's bounds.
fn held_surface_rounds_the_card_corner(stage: &mut PersonStage) -> Bounds<Pixels> {
    let surface = stage.window.visual.debug_bounds("person-held-heading");
    let surface = surface.expect("a heading is held");
    stage.window.visual.update(|window, _| {
        let factor = window.scale_factor();
        let scaled = surface.scale(factor);
        // GPUI paints a rounded quad in parts, each inside its own content mask.
        let quads = window.painted_quads();
        let corner = quads.iter().find(|quad| {
            quad.bounds.origin == scaled.origin
                && quad.bounds.size.width == scaled.size.width
                && quad.content_mask.bounds.origin == scaled.origin
        });
        let corner = corner.expect("the held heading paints its corner");
        assert_eq!(corner.corner_radii.top_left, ThemeRadius::PANEL.scale(factor));
        let painted = corner.bounds.intersect(&corner.content_mask.bounds);
        assert!(painted.bottom() <= scaled.bottom(), "{painted:?} {scaled:?}");
    });
    surface
}

/// Presses the control of `role` that paints `name` within its budget, and answers the names of
/// the calls the press made.
fn press_within_budget(
    stage: &mut PersonStage,
    (role, name): (Role, &str),
    interaction: &'static str,
    cx: &mut TestAppContext,
) -> Vec<String> {
    let calls = stage.browse.line.calls().len();
    stage.click_within(role, name, person_press(interaction), cx);
    let made = stage.browse.line.calls().split_off(calls);
    made.into_iter().map(|call| call.name.to_string()).collect()
}

/// Whether `calls` are those Back makes over a page opened from the person's: it reads the name of
/// the person it returns to.
fn read_backs_name_alone(calls: &[String]) -> bool {
    !calls.is_empty() && calls.iter().all(|call| call.starts_with("subscribe_person_head"))
}

#[gpui::test]
fn more_shows_the_whole_bio(cx: &mut TestAppContext) {
    let mut fixtures = fixtures(Vec::new(), Vec::new());
    let text = "A sentence about this person. ".repeat(40);
    let bio = BridgePersonBio { text, source: BridgePersonSource::Wikipedia };
    let text =
        BridgePersonShownText { bio: Some(bio), links: Some(Vec::new()), discogs_page: None };
    fixtures.shown_text.set((PERSON.into(), "en-US".into()), vec![Ok(text)]);
    let mut stage = PersonStage::open(fixtures, cx);
    let under = stage.control(Role::Text, "From Wikipedia");
    let calls = press_within_budget(&mut stage, (Role::Button, "More"), "person-bio-more", cx);
    assert!(calls.is_empty(), "{calls:?}");
    let painted = stage.window.painted_elements();
    assert!(!painted.iter().any(|(role, name, _)| *role == Role::Button && name == "More"));
    assert!(stage.control(Role::Text, "From Wikipedia").y > under.y);
    stage.close();
}

#[gpui::test]
fn a_member_opens_their_page(cx: &mut TestAppContext) {
    let kind = BridgePersonSectionKind::MemberOf;
    let mut fixtures = fixtures(vec![section(kind.clone(), 1, 1)], Vec::new());
    let member = BridgePersonMember {
        person_id: OTHER.into(),
        name: "Second Name".into(),
        picture: None,
        instruments: Vec::new(),
    };
    let rows = BridgePeopleListRows::PersonMembers {
        rows: vec![member],
        count: 1,
        discogs_pages: BridgeMembershipDiscogsPages { person_page: None, see_all: None },
    };
    fixtures.set_section_list(PERSON, &kind, vec![Ok(rows)]);
    let mut stage = PersonStage::open(fixtures, cx);
    let row = (Role::Button, "Second Name");
    let calls = press_within_budget(&mut stage, row, "person-member", cx);
    assert!(read_backs_name_alone(&calls), "{calls:?}");
    let page = stage.browse.ui.read_with(cx, |ui, _| ui.library_pages().last().cloned());
    assert_eq!(page, Some(LibraryPage::Person(OTHER.into())));
    stage.close();
}

/// A section the person no longer has ends its list, whose later failures say nothing.
#[gpui::test]
fn a_section_that_left_ends_its_list(cx: &mut TestAppContext) {
    let kind = BridgePersonSectionKind::Works;
    let mut fixtures = fixtures(vec![section(kind.clone(), 8, 5)], Vec::new());
    fixtures.set_section_list(PERSON, &kind, vec![Ok(works(8, 5, false))]);
    let mut stage = PersonStage::open(fixtures, cx);
    stage.people.set_section_list(PERSON, &kind, vec![Ok(works(0, 0, false))]);
    stage.people.answer_listing(PERSON, listing(Vec::new()));
    let count = BridgePeopleListCount { rows: 0, items: 0 };
    stage.people.answer_count(&list_key(kind.clone()), Ok(count));
    stage.settle(cx);
    assert!(!named(&mut stage, "Works"));
    stage.people.fail_section_window(PERSON, &kind, failure());
    stage.settle(cx);
    assert_eq!(stage.take_error(), None);
    stage.close();
}

/// A section whose rows say that it has none, before the sections answer, draws none and reads
/// its list once.
#[gpui::test]
fn a_section_that_counts_nothing_reads_its_list_once(cx: &mut TestAppContext) {
    let kind = BridgePersonSectionKind::Works;
    let mut fixtures = fixtures(vec![section(kind.clone(), 8, 5)], Vec::new());
    fixtures.set_section_list(PERSON, &kind, vec![Ok(works(8, 5, false))]);
    let mut stage = PersonStage::open(fixtures, cx);
    stage.window_answers(kind, works(0, 0, false), 0, cx);
    assert_eq!(stage.calls("subscribe_person_listing_count").len(), 1);
    let words = stage.words();
    assert!(words.iter().any(|word| word == "Works"), "{words:?}");
    assert!(!words.iter().any(|word| word == "Work Title 0"), "{words:?}");
    stage.people.answer_listing(PERSON, listing(Vec::new()));
    stage.settle(cx);
    assert!(!named(&mut stage, "Works"));
    stage.close();
}

/// The page of a person with two bands and thirty works, twenty of them shown.
fn works_below_bands(cx: &mut TestAppContext) -> PersonStage {
    let (bands, works_kind) = (BridgePersonSectionKind::MemberOf, BridgePersonSectionKind::Works);
    let sections = vec![section(bands.clone(), 2, 2), section(works_kind.clone(), 30, 20)];
    let mut fixtures = fixtures(sections, Vec::new());
    fixtures.set_section_list(PERSON, &bands, vec![Ok(members(0, 2))]);
    fixtures.set_section_list(PERSON, &works_kind, vec![Ok(works(30, 20, false))]);
    PersonStage::open(fixtures, cx)
}

/// `count` bands numbered from `first` on.
fn members(first: usize, count: usize) -> BridgePeopleListRows {
    let rows = (first..first + count)
        .map(|number| BridgePersonMember {
            person_id: format!("band-{number}"),
            name: format!("Band Name {number}"),
            picture: None,
            instruments: Vec::new(),
        })
        .collect::<Vec<_>>();
    BridgePeopleListRows::PersonMembers {
        count: rows.len() as u64,
        rows,
        discogs_pages: BridgeMembershipDiscogsPages { person_page: None, see_all: None },
    }
}

/// The `count` works numbered from `first` on, each followed by its `parts` parts.
fn works_with_parts(first: usize, count: usize, parts: usize) -> BridgeListedRows {
    let rows = held_works(works_from(first, count)).into_iter().flat_map(|work| {
        let parts: Vec<_> = (1..=parts).map(|number| part_of(&work, number)).collect();
        std::iter::once(work).chain(parts)
    });
    credited_works(rows.collect())
}

/// The part `number` of `work`.
fn part_of(work: &BridgePersonWork, number: usize) -> BridgePersonWork {
    let mut part = work.clone();
    part.id = 1000 + work.id * 10 + number as i64;
    part.work.work_id = format!("{}-{number}", work.work.work_id);
    part.work.title = format!("{}.{number}", work.work.title);
    part.part = true;
    part
}

/// A *Works* section of `count` works, whose first five fill `shown` rows.
fn works_section(count: u64, shown: u64) -> BridgeListedSection {
    let kind = BridgePersonSectionKind::Works;
    BridgeListedSection { most: 5, shows_see_all: count > 5, ..section(kind, count, shown) }
}

/// A *Members* section of `count` people, at most the five that the page shows of it.
fn members_section(count: u64) -> BridgeListedSection {
    let kind = BridgePersonSectionKind::Members;
    BridgeListedSection { most: 5, ..section(kind, count, count) }
}

/// The sections of a person with the section `works` above twenty bands.
fn above_bands(works: BridgeListedSection) -> Vec<BridgeListedSection> {
    vec![works, section(BridgePersonSectionKind::MemberOf, 20, 20)]
}

/// The page of a person whose section `works` lists `rows`, above twenty bands.
fn works_above_bands<R: WholeRows>(
    works: BridgeListedSection,
    rows: R,
    cx: &mut TestAppContext,
) -> PersonStage {
    let works_kind = works.kind.clone();
    let mut fixtures = fixtures(above_bands(works), Vec::new());
    fixtures.set_section_list(PERSON, &works_kind, vec![Ok(rows)]);
    fixtures.set_section_list(PERSON, &BridgePersonSectionKind::MemberOf, vec![Ok(members(0, 20))]);
    PersonStage::open(fixtures, cx)
}

/// Scroll until the middle of the row of work `to` is near the page's top.
fn scroll_into_works(stage: &mut PersonStage, to: usize, cx: &TestAppContext) {
    scroll_into(stage, "Work Title ", to, cx);
}

/// Scroll until the middle of the row `to` of the first section, whose rows' texts start with
/// `prefix`, is near the page's top.
fn scroll_into(stage: &mut PersonStage, prefix: &str, to: usize, cx: &TestAppContext) {
    let name = stage.tops("Person Name")[0].1;
    let rows = stage.tops(prefix);
    let pitch = rows[1].1 - rows[0].1;
    stage.scroll_down(rows[0].1 - name + pitch * (to as f32 + 0.5), cx);
}

#[gpui::test]
fn a_row_in_a_section_above_leaves_the_top_row_in_place(cx: &mut TestAppContext) {
    let mut stage = works_below_bands(cx);
    let bands = BridgePersonSectionKind::MemberOf;
    let works_kind = BridgePersonSectionKind::Works;
    scroll_into_works(&mut stage, 8, cx);
    assert!(stage.reported(works_kind.clone()).0 > 0);
    let before = stage.tops("Work Title ");
    let sections = vec![section(bands.clone(), 3, 3), section(works_kind, 30, 20)];
    stage.people.answer_listing(PERSON, listing(sections));
    stage.list_changed(bands, members(0, 3), 0, cx);
    assert_eq!(stage.tops("Work Title "), before);
    stage.close();
}

#[gpui::test]
fn a_row_that_arrives_above_in_its_section_leaves_the_top_row_in_place(cx: &mut TestAppContext) {
    let mut stage = works_below_bands(cx);
    let kind = BridgePersonSectionKind::Works;
    scroll_into_works(&mut stage, 8, cx);
    let before = stage.tops("Work Title ");
    let rows = below(works_from(100, 1), works(30, 20, false));
    stage.work.take();
    stage.list_changed(kind, rows, 1, cx);
    person_rows_arrive().check(&stage.work.take()).unwrap();
    assert_eq!(stage.tops("Work Title "), before);
    stage.close();
}

/// A page of a list that bae stores moves the share of the line above the sections.
#[gpui::test]
fn another_share_as_a_section_below_changes_leaves_the_top_row_in_place(cx: &mut TestAppContext) {
    let listed = works_section(30, 20);
    let mut stage = works_above_bands(listed.clone(), works(30, 20, false), cx);
    let fetching = |share, bands| {
        let bands = section(BridgePersonSectionKind::MemberOf, 20, bands);
        let mut listing = listing(vec![listed.clone(), bands]);
        listing.notice = Some(BridgeListsNotice::Fetching { share: Some(share) });
        listing
    };
    stage.people.answer_listing(PERSON, fetching(0.25, 20));
    stage.settle(cx);
    scroll_into_works(&mut stage, 8, cx);
    let before = stage.tops("Work Title ");
    stage.people.answer_listing(PERSON, fetching(0.5, 10));
    stage.settle(cx);
    assert_eq!(stage.tops("Work Title "), before);
    stage.close();
}

/// The sections answer apart from a section's list, which can hear of a new row first.
#[gpui::test]
fn a_row_that_arrives_before_its_section_counts_it_leaves_the_top_row_in_place(
    cx: &mut TestAppContext,
) {
    let kind = BridgePersonSectionKind::Works;
    let mut stage = works_above_bands(works_section(3, 3), works(3, 3, false), cx);
    scroll_into_works(&mut stage, 2, cx);
    // Past the row above the last work, which is then the only work on screen.
    stage.scroll_down(px(45.), cx);
    assert_eq!(stage.reported(kind.clone()), (2, true));
    let before = stage.tops("Work Title ");
    let rows = showing(below(works_from(100, 1), works(3, 3, false)), 4);
    stage.list_changed(kind, rows, 1, cx);
    let sections = above_bands(works_section(4, 4));
    stage.people.answer_listing(PERSON, listing(sections));
    stage.settle(cx);
    assert_eq!(stage.tops("Work Title "), before);
    stage.close();
}

/// A part adds a row and no item, so the list and the sections count the same works before the
/// sections answer with the row.
#[gpui::test]
fn a_part_that_arrives_before_its_section_counts_it_leaves_the_top_row_in_place(
    cx: &mut TestAppContext,
) {
    let kind = BridgePersonSectionKind::Works;
    let mut stage = works_above_bands(works_section(3, 3), works(3, 3, false), cx);
    scroll_into_works(&mut stage, 2, cx);
    // Past the row above the last work, which is then the only work on screen.
    stage.scroll_down(px(45.), cx);
    assert_eq!(stage.reported(kind.clone()), (2, true));
    let before = stage.tops("Work Title ");
    let mut rows = held_works(works(3, 3, false));
    rows.insert(1, part_of(&rows[0], 1));
    stage.work.take();
    let rows = credited_works(rows);
    stage.list_changed(kind, rows, 1, cx);
    person_rows_arrive().check(&stage.work.take()).unwrap();
    let sections = above_bands(works_section(3, 4));
    stage.people.answer_listing(PERSON, listing(sections));
    stage.settle(cx);
    person_rows_arrive().check(&stage.work.take()).unwrap();
    assert_eq!(stage.tops("Work Title "), before);
    stage.close();
}

/// A work that arrives with its parts adds rows to what a section shows of its first works, and
/// the section's list can hear of it before the sections do.
#[gpui::test]
fn a_work_with_parts_ahead_of_its_section_count_leaves_the_top_row_in_place(
    cx: &mut TestAppContext,
) {
    let kind = BridgePersonSectionKind::Works;
    let seven = showing(works_with_parts(0, 7, 2), 15);
    let mut stage = works_above_bands(works_section(7, 15), seven.clone(), cx);
    scroll_into_works(&mut stage, 11, cx);
    assert_eq!(stage.reported(kind.clone()), (10, true));
    let top = stage.tops("Work Title ")[0].clone();
    let rows = showing(below(works_with_parts(100, 1, 4), seven), 17);
    stage.work.take();
    stage.list_changed(kind, rows, 5, cx);
    person_rows_reach_kept_row().check(&stage.work.take()).unwrap();
    let sections = above_bands(works_section(8, 17));
    stage.people.answer_listing(PERSON, listing(sections));
    stage.settle(cx);
    person_rows_arrive().check(&stage.work.take()).unwrap();
    assert_eq!(stage.tops("Work Title ")[0], top);
    stage.close();
}

/// A part under one of the first five works moves where the page ends the section, which the
/// list's answer says with its rows.
#[gpui::test]
fn a_part_above_the_last_shown_row_leaves_the_top_row_in_place(cx: &mut TestAppContext) {
    let kind = BridgePersonSectionKind::Works;
    let seven = showing(works_with_parts(0, 7, 2), 15);
    let mut stage = works_above_bands(works_section(7, 15), seven.clone(), cx);
    scroll_into_works(&mut stage, 14, cx);
    // Past the row above the last work shown, which is then the only work on screen.
    stage.scroll_down(px(45.), cx);
    assert_eq!(stage.reported(kind.clone()), (14, true));
    let before = stage.tops("Work Title ");
    let mut rows = held_works(seven);
    rows.insert(3, part_of(&rows[0], 3));
    let rows = showing(credited_works(rows), 16);
    let count = FakePeople::count_of(&rows);
    let key = list_key(kind.clone());
    stage.window_answers(kind, rows, 1, cx);
    assert_eq!(stage.tops("Work Title "), before);
    let sections = above_bands(works_section(7, 16));
    stage.people.answer_listing(PERSON, listing(sections));
    stage.settle(cx);
    assert_eq!(stage.tops("Work Title "), before);
    stage.people.answer_count(&key, Ok(count));
    stage.settle(cx);
    assert_eq!(stage.tops("Work Title "), before);
    stage.close();
}

/// A section that shows all its rows can list one more before the sections count it.
#[gpui::test]
fn a_member_that_arrives_before_its_section_counts_it_leaves_the_top_row_in_place(
    cx: &mut TestAppContext,
) {
    let kind = BridgePersonSectionKind::Members;
    let mut stage = works_above_bands(members_section(3), members(100, 3), cx);
    scroll_into(&mut stage, "Band Name ", 2, cx);
    // Past the row above the last member, which is then the only member on screen.
    stage.scroll_down(px(45.), cx);
    assert_eq!(stage.reported(kind.clone()), (2, true));
    let before = stage.tops("Band Name ");
    let rows = members_below(members(200, 1), members(100, 3));
    let count = FakePeople::count_of(&rows);
    let key = list_key(kind.clone());
    stage.window_answers(kind.clone(), rows, 1, cx);
    assert_eq!(stage.tops("Band Name "), before);
    let sections = above_bands(members_section(4));
    stage.people.answer_listing(PERSON, listing(sections));
    stage.settle(cx);
    assert_eq!(stage.tops("Band Name "), before);
    stage.people.answer_count(&key, Ok(count));
    stage.settle(cx);
    assert_eq!(stage.tops("Band Name "), before);
    stage.close();
}

/// A list's first window can have fewer rows than the page shows of the section, as the three
/// of a screen that holds no row yet.
#[gpui::test]
fn a_first_window_shorter_than_its_section_leaves_the_section_its_places(cx: &mut TestAppContext) {
    let kind = BridgePersonSectionKind::Members;
    let BridgePeopleListRows::PersonMembers { rows, .. } = members(100, 3) else {
        unreachable!("members gives members");
    };
    let first = BridgePeopleListRows::PersonMembers {
        rows,
        count: 5,
        discogs_pages: BridgeMembershipDiscogsPages { person_page: None, see_all: None },
    };
    let mut stage = works_above_bands(members_section(5), first, cx);
    let under = stage.tops("Member of");
    stage.window_answers(kind, members(100, 5), 0, cx);
    assert_eq!(stage.tops("Member of"), under);
    stage.close();
}

#[gpui::test]
fn a_member_that_leaves_before_the_count_leaves_no_blank_row(cx: &mut TestAppContext) {
    let kind = BridgePersonSectionKind::Members;
    let mut stage = works_above_bands(members_section(3), members(100, 3), cx);
    let before = stage.tops("Member of");
    let rows = stage.tops("Band Name ");
    let pitch = rows[1].1 - rows[0].1;
    let key = list_key(kind.clone());
    stage.window_answers(kind, members(100, 2), 0, cx);
    let under = stage.tops("Member of");
    assert_eq!(under[0].1, before[0].1 - pitch);
    stage.people.answer_count(&key, Ok(FakePeople::count_of(&members(100, 2))));
    stage.settle(cx);
    assert_eq!(stage.tops("Member of"), under);
    let sections = above_bands(members_section(2));
    stage.people.answer_listing(PERSON, listing(sections));
    stage.settle(cx);
    assert_eq!(stage.tops("Member of"), under);
    stage.close();
}

#[gpui::test]
fn the_last_member_that_leaves_before_the_sections_leaves_no_blank_row(cx: &mut TestAppContext) {
    let kind = BridgePersonSectionKind::Members;
    let mut stage = works_above_bands(members_section(1), members(100, 1), cx);
    let before = stage.tops("Member of");
    stage.window_answers(kind, members(0, 0), 0, cx);
    let under = stage.tops("Member of");
    assert!(under[0].1 < before[0].1);
    let sections = above_bands(members_section(0));
    stage.people.answer_listing(PERSON, listing(sections));
    stage.settle(cx);
    assert_eq!(stage.tops("Member of"), under);
    stage.close();
}

/// Core moves a list's window with the row that the screen keeps, so a section that shows its
/// first rows alone stops keeping a row that left it.
#[gpui::test]
fn a_section_stops_keeping_a_top_row_that_leaves_it(cx: &mut TestAppContext) {
    let mut stage = works_below_bands(cx);
    let kind = BridgePersonSectionKind::Works;
    scroll_into_works(&mut stage, 8, cx);
    let report = format!("({:?}, ", list_key(kind.clone()));
    let reported = stage.calls("people_list_view.set_visible").len();
    let rows = below(works_from(100, 40), works(30, 20, false));
    stage.list_changed(kind.clone(), rows, 40, cx);
    let bands = section(BridgePersonSectionKind::MemberOf, 2, 2);
    let sections = vec![bands, section(kind, 70, 20)];
    stage.people.answer_listing(PERSON, listing(sections));
    stage.settle(cx);
    let reports = stage.calls("people_list_view.set_visible").split_off(reported);
    assert!(
        reports.iter().any(|call| call.starts_with(&report) && !call.ends_with(", keeps")),
        "{reports:?}"
    );
    stage.close();
}

#[gpui::test]
fn the_section_with_the_top_row_alone_reports_that_it_keeps_it(cx: &mut TestAppContext) {
    let (works_kind, albums_kind) =
        (BridgePersonSectionKind::Works, BridgePersonSectionKind::Albums);
    let sections = vec![section(works_kind.clone(), 30, 20), section(albums_kind.clone(), 40, 8)];
    let mut fixtures = fixtures(sections, Vec::new());
    fixtures.set_section_list(PERSON, &works_kind, vec![Ok(works(30, 20, false))]);
    fixtures.set_section_list(PERSON, &albums_kind, vec![Ok(albums(40))]);
    let mut stage = PersonStage::open(fixtures, cx);
    scroll_into_works(&mut stage, 17, cx);
    assert!(stage.reported(works_kind).1);
    assert!(!stage.reported(albums_kind).1);
    stage.close();
}

/// The page of a person with two bands, eight works and thirty members, all of them shown.
fn works_between_bands_and_members(cx: &mut TestAppContext) -> PersonStage {
    let (bands, works_kind) = (BridgePersonSectionKind::MemberOf, BridgePersonSectionKind::Works);
    let members_kind = BridgePersonSectionKind::Members;
    let mut fixtures = fixtures(bands_works_members(2, 8).sections, Vec::new());
    fixtures.set_section_list(PERSON, &bands, vec![Ok(members(0, 2))]);
    fixtures.set_section_list(PERSON, &works_kind, vec![Ok(works(8, 8, false))]);
    fixtures.set_section_list(PERSON, &members_kind, vec![Ok(members(200, 30))]);
    PersonStage::open(fixtures, cx)
}

/// The sections of [`works_between_bands_and_members`] with `bands` bands and `works` works.
fn bands_works_members(bands: u64, works: u64) -> BridgePersonListing {
    let sections = vec![
        section(BridgePersonSectionKind::MemberOf, bands, bands),
        section(BridgePersonSectionKind::Works, works, works),
        section(BridgePersonSectionKind::Members, 30, 30),
    ];
    listing(sections)
}

#[gpui::test]
fn the_header_at_the_top_stays_as_a_row_arrives(cx: &mut TestAppContext) {
    let kind = BridgePersonSectionKind::MemberOf;
    let mut stage = works_between_bands_and_members(cx);
    // The person's name, which the works' composer lines repeat further down.
    let name = stage.tops("Person Name")[0].clone();
    let heading = stage.tops("Member of");
    let first = stage.tops("Band Name ")[0].1;
    // The header is on top, so no section keeps a top row, and core moves no window.
    assert!(!stage.reported(kind.clone()).1);
    stage.work.take();
    stage.people.answer_listing(PERSON, bands_works_members(3, 8));
    stage.list_changed(kind, members_below(members(100, 1), members(0, 2)), 0, cx);
    person_section_gains_row().check(&stage.work.take()).unwrap();
    assert_eq!(stage.tops("Person Name")[0], name);
    assert_eq!(stage.tops("Member of"), heading);
    assert_eq!(stage.tops("Band Name ")[0], ("Band Name 100".to_owned(), first));
    stage.close();
}

#[gpui::test]
fn a_row_that_arrives_first_shows_under_the_heading_at_the_top(cx: &mut TestAppContext) {
    let kind = BridgePersonSectionKind::Works;
    let mut stage = works_between_bands_and_members(cx);
    // The first work is still whole, under the heading that is on top of the page.
    scroll_into_works(&mut stage, 0, cx);
    assert!(!stage.reported(kind.clone()).1);
    let first = stage.tops("Work Title ")[0].clone();
    assert_eq!(first.0, "Work Title 0");
    stage.work.take();
    stage.people.answer_listing(PERSON, bands_works_members(2, 9));
    let rows = showing(below(works_from(100, 1), works(8, 8, false)), 9);
    stage.list_changed(kind, rows, 0, cx);
    person_section_gains_row().check(&stage.work.take()).unwrap();
    assert_eq!(stage.tops("Work Title ")[0], ("Work Title 100".to_owned(), first.1));
    stage.close();
}

mod a_section_that_leaves_from_the_top_leaves_the_page_there {
    use super::*;

    #[gpui::test]
    fn with_its_heading_on_top(cx: &mut TestAppContext) {
        works_leave_from_the_top(None, cx);
    }

    #[gpui::test]
    fn with_a_row_on_top(cx: &mut TestAppContext) {
        works_leave_from_the_top(Some(2), cx);
    }
}

/// Take the works off a page scrolled into them, with the row of work `on_top` on top, or
/// their heading when None, and check that the page stays at its offset, which moves the
/// members under the works up by the works' section's height.
fn works_leave_from_the_top(on_top: Option<usize>, cx: &mut TestAppContext) {
    let mut stage = works_between_bands_and_members(cx);
    stage.show_errors();
    let bands = stage.tops("Member of")[0].1;
    let works_heading = stage.tops("Works")[0].1;
    let rows = stage.tops("Work Title ");
    // The works have six rows more than the bands.
    let height = works_heading - bands + (rows[1].1 - rows[0].1) * 6.;
    match on_top {
        None => scroll_into_works(&mut stage, 0, cx),
        Some(row) => {
            scroll_into_works(&mut stage, row, cx);
            stage.scroll_down(px(45.), cx);
        }
    }
    assert_eq!(stage.reported(BridgePersonSectionKind::Works).1, on_top.is_some());
    // The lowest member on screen, which stays on it as the works leave.
    let (member, before) = stage.tops("Band Name 2").pop().expect("a member shows");
    let sections = vec![
        section(BridgePersonSectionKind::MemberOf, 2, 2),
        section(BridgePersonSectionKind::Members, 30, 30),
    ];
    stage.work.take();
    stage.people.answer_listing(PERSON, listing(sections));
    stage.settle(cx);
    person_section_leaves().check(&stage.work.take()).unwrap();
    assert_eq!(stage.tops(&member), [(member.clone(), before - height)]);
    assert_eq!(stage.take_error(), None);
    stage.close();
}

#[gpui::test]
fn a_row_pushed_past_its_sections_end_leaves_the_page_there(cx: &mut TestAppContext) {
    let (kind, members_kind) = (BridgePersonSectionKind::Works, BridgePersonSectionKind::Members);
    let sections = vec![section(kind.clone(), 30, 8), section(members_kind.clone(), 30, 30)];
    let mut fixtures = fixtures(sections, Vec::new());
    fixtures.set_section_list(PERSON, &kind, vec![Ok(works(30, 8, false))]);
    fixtures.set_section_list(PERSON, &members_kind, vec![Ok(members(200, 30))]);
    let mut stage = PersonStage::open(fixtures, cx);
    stage.show_errors();
    // The last row the page shows of the works is on top.
    scroll_into_works(&mut stage, 7, cx);
    stage.scroll_down(px(45.), cx);
    assert_eq!(stage.reported(kind.clone()), (7, true));
    let last = stage.tops("Work Title ").pop().expect("the last work shows");
    assert_eq!(last.0, "Work Title 7");
    let members_heading = stage.tops("Members");
    stage.work.take();
    let rows = showing(below(works_from(100, 1), works(30, 8, false)), 8);
    stage.list_changed(kind, rows, 1, cx);
    person_row_leaves_preview().check(&stage.work.take()).unwrap();
    assert_eq!(stage.tops("Work Title ").pop(), Some(("Work Title 6".to_owned(), last.1)));
    assert_eq!(stage.tops("Members"), members_heading);
    assert_eq!(stage.take_error(), None);
    stage.close();
}

/// Each failure after a section's rows arrived shows, one like the last included.
#[gpui::test]
fn each_failure_after_the_rows_shows(cx: &mut TestAppContext) {
    let kind = BridgePersonSectionKind::Works;
    let mut fixtures = fixtures(vec![section(kind.clone(), 8, 5)], Vec::new());
    fixtures.set_section_list(PERSON, &kind, vec![Ok(works(8, 5, false))]);
    let mut stage = PersonStage::open(fixtures, cx);
    for _ in 0..2 {
        stage.people.fail_section_window(PERSON, &kind, failure());
        stage.settle(cx);
        assert!(stage.take_error().is_some());
    }
    stage.close();
}

#[gpui::test]
fn a_change_of_language_reads_the_bio_again(cx: &mut TestAppContext) {
    let mut fixtures = fixtures(Vec::new(), Vec::new());
    for (language, text) in [("en-US", "An English bio."), ("is", "An Icelandic bio.")] {
        let bio = BridgePersonBio { text: text.into(), source: BridgePersonSource::Wikipedia };
        let shown =
            BridgePersonShownText { bio: Some(bio), links: Some(Vec::new()), discogs_page: None };
        fixtures.shown_text.set((PERSON.into(), language.into()), vec![Ok(shown)]);
    }
    let mut stage = PersonStage::open(fixtures, cx);
    assert!(named(&mut stage, "An English bio."));
    let sections = stage.calls("subscribe_person_listing").len();
    let languages = vec!["is".into()];
    let locales = LocalePreferences { languages, ..Default::default() }.resolve();
    stage.strings.update(cx, |strings, cx| strings.refresh(locales, cx));
    stage.settle(cx);
    assert!(named(&mut stage, "An Icelandic bio."), "{:?}", stage.words());
    assert_eq!(stage.calls("subscribe_person_listing").len(), sections);
    stage.close();
}

fn failure() -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "the read failed")
}
