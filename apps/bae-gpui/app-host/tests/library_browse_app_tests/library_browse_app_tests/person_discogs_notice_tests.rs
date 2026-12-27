//! Discogs' data notice on a person's screens: at the end of their page's header, under the
//! rows of Members, and where the notice leaves a screen with the keys on it.

use bae_gpui_bae_kit::{
    bridge_discogs_data_notice, BridgeMembershipDiscogsPages, BridgePeopleListRows,
    BridgePersonBio, BridgePersonMember, BridgePersonSectionKind, BridgePersonShownText,
    BridgePersonSource, BridgePersonSourcePictures,
};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_work_budgets::{person_edit_read, person_press, person_see_all};
use gpui::TestAppContext;

use super::{
    person_edit_stage::{editor_fixtures, kept_pictures, open_editor},
    person_stage::{fixtures, list_key, section, PersonStage, PERSON},
};

const PAGE: &str = "https://www.discogs.com/artist/1";

fn text(source: BridgePersonSource, page: Option<&str>) -> BridgePersonShownText {
    let bio = BridgePersonBio { text: "A bio.".into(), source };
    let discogs_page = page.map(|page| page.parse().expect("a valid address"));
    BridgePersonShownText { bio: Some(bio), links: None, discogs_page }
}

/// The page of a person whose head shows `shown`.
fn head_stage(shown: BridgePersonShownText, cx: &mut TestAppContext) -> PersonStage {
    let mut fixtures = fixtures(Vec::new(), Vec::new());
    fixtures.shown_text.set((PERSON.into(), "en-US".into()), vec![Ok(shown)]);
    PersonStage::open(fixtures, cx)
}

/// The page of a band of `count` members, of which the page shows the first five at most, and
/// whose notice pages are `discogs_pages`.
fn members_stage(
    count: usize,
    discogs_pages: BridgeMembershipDiscogsPages,
    cx: &mut TestAppContext,
) -> PersonStage {
    let kind = BridgePersonSectionKind::Members;
    let shown = count.min(5) as u64;
    let mut fixtures = fixtures(vec![section(kind.clone(), count as u64, shown)], Vec::new());
    let rows = (0..count)
        .map(|number| BridgePersonMember {
            person_id: format!("member-{number}"),
            name: format!("Member Name {number}"),
            picture: None,
            instruments: Vec::new(),
        })
        .collect::<Vec<_>>();
    let count = rows.len() as u64;
    let rows = BridgePeopleListRows::PersonMembers { rows, count, discogs_pages };
    fixtures.lists.set(list_key(kind), vec![Ok(rows)]);
    PersonStage::open(fixtures, cx)
}

fn notices(stage: &mut PersonStage) -> usize {
    let notice = bridge_discogs_data_notice();
    stage.words().iter().filter(|word| **word == notice).count()
}

fn press_notice(stage: &mut PersonStage, interaction: &'static str, cx: &mut TestAppContext) {
    let notice = bridge_discogs_data_notice();
    stage.click_within(Role::Link, &notice, person_press(interaction), cx);
}

#[gpui::test]
fn the_discogs_notice_opens_the_page_with_the_data(cx: &mut TestAppContext) {
    let mut stage = head_stage(text(BridgePersonSource::Discogs, Some(PAGE)), cx);
    assert_eq!(notices(&mut stage), 1);
    assert!(!stage.words().iter().any(|word| word.starts_with("From ")));
    press_notice(&mut stage, "person-head-discogs-data-notice", cx);
    assert_eq!(*stage.opened.borrow(), [PAGE]);
    stage.close();
}

#[gpui::test]
fn a_bio_from_another_source_has_no_discogs_notice(cx: &mut TestAppContext) {
    let mut stage = head_stage(text(BridgePersonSource::Wikipedia, None), cx);
    assert!(stage.words().iter().any(|word| word == "From Wikipedia"));
    assert_eq!(notices(&mut stage), 0);
    stage.close();
}

#[gpui::test]
fn a_picture_from_discogs_alone_brings_the_notice(cx: &mut TestAppContext) {
    let discogs_page = Some(PAGE.parse().expect("a valid address"));
    let shown = BridgePersonShownText { bio: None, links: None, discogs_page };
    let mut stage = head_stage(shown, cx);
    assert_eq!(notices(&mut stage), 1);
    stage.close();
}

#[gpui::test]
fn a_discogs_notice_that_leaves_the_page_gives_its_keys_to_the_page(cx: &mut TestAppContext) {
    let mut stage = head_stage(text(BridgePersonSource::Discogs, Some(PAGE)), cx);
    stage.window.activate_accessibility();
    press_notice(&mut stage, "person-head-discogs-data-notice-before-it-leaves", cx);
    assert_eq!(stage.window.focused_aria()["label"], bridge_discogs_data_notice());

    let changed = text(BridgePersonSource::Wikipedia, None);
    stage.people.answer_shown_text(PERSON, "en-US", changed);
    stage.settle(cx);
    assert_eq!(notices(&mut stage), 0);
    stage.window.shortcut("tab");
    let focused = stage.window.focused_aria();
    assert!(focused["label"].is_string(), "{focused:?}");
    stage.close();
}

#[gpui::test]
fn the_members_discogs_notice_opens_the_page_with_the_data(cx: &mut TestAppContext) {
    let page = Some(PAGE.parse().expect("a valid address"));
    let pages = BridgeMembershipDiscogsPages { person_page: page.clone(), see_all: page };
    let mut stage = members_stage(1, pages, cx);
    assert_eq!(notices(&mut stage), 1);
    press_notice(&mut stage, "person-members-discogs-data-notice", cx);
    assert_eq!(*stage.opened.borrow(), [PAGE]);
    stage.close();
}

#[gpui::test]
fn members_discogs_did_not_name_have_no_notice(cx: &mut TestAppContext) {
    let pages = BridgeMembershipDiscogsPages { person_page: None, see_all: None };
    let mut stage = members_stage(1, pages, cx);
    assert!(stage.words().iter().any(|word| word == "Member Name 0"));
    assert_eq!(notices(&mut stage), 0);
    stage.close();
}

#[gpui::test]
fn see_all_has_the_notice_for_members_the_page_does_not_show(cx: &mut TestAppContext) {
    let see_all = Some(PAGE.parse().expect("a valid address"));
    let pages = BridgeMembershipDiscogsPages { person_page: None, see_all };
    let mut stage = members_stage(6, pages, cx);
    assert_eq!(notices(&mut stage), 0);
    stage.click_within(Role::Link, "See all", person_see_all("person-members-see-all"), cx);
    assert_eq!(notices(&mut stage), 1);
    press_notice(&mut stage, "person-members-see-all-discogs-data-notice", cx);
    assert_eq!(*stage.opened.borrow(), [PAGE]);
    stage.close();
}

#[gpui::test]
fn a_discogs_notice_that_leaves_the_pictures_gives_its_keys_to_the_sheet(cx: &mut TestAppContext) {
    let mut fixtures = editor_fixtures();
    let mut kept = kept_pictures(&[("kept-1", true)]).pictures.remove(0);
    kept.discogs_page = Some(PAGE.parse().expect("a valid address"));
    let answer = vec![Ok(Some(kept))];
    fixtures.editor.picture.set((PERSON.into(), "kept-1".into()), answer);
    let sources =
        BridgePersonSourcePictures { sections: Vec::new(), asking: None, unreachable: None };
    fixtures.editor.source_pictures.set(PERSON.into(), vec![Ok(sources)]);
    let mut stage = PersonStage::open(fixtures, cx);
    open_editor(&mut stage, cx);
    let browse = person_edit_read("person-browse-sources");
    stage.click_within(Role::Button, "Browse sources…", browse, cx);
    stage.window.click("kept-picture:kept-1");
    stage.settle(cx);
    stage.window.activate_accessibility();
    press_notice(&mut stage, "picture-viewer-discogs-data-notice-before-it-leaves", cx);
    assert_eq!(stage.window.focused_aria()["label"], bridge_discogs_data_notice());

    // Another device removed the picture.
    stage.people.answer_picture(PERSON, "kept-1", None);
    stage.settle(cx);
    assert_eq!(notices(&mut stage), 0);
    stage.window.shortcut("tab");
    let focused = stage.window.focused_aria();
    assert!(focused["label"].is_string(), "{focused:?}");
    stage.close();
}
