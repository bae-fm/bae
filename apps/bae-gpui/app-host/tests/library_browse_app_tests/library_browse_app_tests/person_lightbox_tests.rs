//! A person's pictures over their page: what opens them, the order the arrow keys go through
//! them in, and what the lightbox says without a picture.

use bae_gpui_app_host::pictures::blank_png;
use bae_gpui_app_test_support::click;
use bae_gpui_bae_kit::{
    BridgeCoverImageSource, BridgeFetchedSource, BridgeImageRef, BridgeLibraryImageType,
    BridgeLinkedRecord, BridgeLookupCatalog, BridgePersonGallery, BridgePersonGalleryGroup,
    BridgePersonGalleryImage, BridgePersonGalleryNeighbours, BridgePersonGalleryPicture,
};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_fake_core::FakeImages;
use bae_gpui_work_budgets::{
    person_lightbox_close, person_lightbox_open, person_lightbox_step, WorkBudget,
};
use gpui::{Bounds, MouseButton, Pixels, TestAppContext};

use super::person_stage::{add_person, fixtures, head, PersonStage, PERSON};

const NAME: &str = "Person Name";
const KEPT: &str = "Kept in your library";
const FROM_COMMONS: &str = "From Wikimedia Commons";

fn image(id: &str) -> BridgeImageRef {
    BridgeImageRef {
        id: id.into(),
        version: "1".into(),
        image_type: BridgeLibraryImageType::PersonPicture,
    }
}

fn address(id: &str) -> String {
    format!("https://example.invalid/{id}")
}

fn pictures(
    ids: &[&str],
    image: impl Fn(&str) -> BridgePersonGalleryImage,
) -> Vec<BridgePersonGalleryPicture> {
    let picture = |id: &&str| BridgePersonGalleryPicture {
        id: (*id).into(),
        image: image(id),
        discogs_page: None,
        neighbours: None,
    };
    ids.iter().map(picture).collect()
}

fn kept(ids: &[&str]) -> BridgePersonGalleryGroup {
    let image = |id: &str| BridgePersonGalleryImage::Kept { image: image(id) };
    BridgePersonGalleryGroup::Library { pictures: pictures(ids, image) }
}

/// Wikimedia Commons' one picture.
fn commons() -> BridgePersonGalleryGroup {
    let source = BridgeFetchedSource::Commons;
    let image = |id: &str| BridgePersonGalleryImage::Source { source, url: address(id) };
    BridgePersonGalleryGroup::Source { source, pictures: pictures(&["commons"], image) }
}

/// The gallery of `groups`, each picture with its neighbours, open on the first.
fn gallery(mut groups: Vec<BridgePersonGalleryGroup>) -> BridgePersonGallery {
    let ids: Vec<_> = groups
        .iter()
        .flat_map(|group| group.pictures())
        .map(|picture| picture.id.clone())
        .collect();
    if ids.len() > 1 {
        let pictures = groups.iter_mut().flat_map(|group| group.pictures_mut());
        for (at, picture) in pictures.enumerate() {
            picture.neighbours = Some(BridgePersonGalleryNeighbours {
                previous: ids[(at + ids.len() - 1) % ids.len()].clone(),
                next: ids[(at + 1) % ids.len()].clone(),
            });
        }
    }
    BridgePersonGallery::Pictures {
        opens_on: groups[0].pictures()[0].clone(),
        shows_strip: ids.len() > 1 || groups.iter().any(|group| group.pictures().is_empty()),
        keeps_discogs_line: false,
        groups,
    }
}

/// The page of a person who has a photo, a linked record or neither, whose lightbox reads
/// `gallery`.
fn open(
    has_photo: bool,
    has_record: bool,
    gallery: BridgePersonGallery,
    cx: &mut TestAppContext,
) -> PersonStage {
    let mut fixtures = fixtures(Vec::new(), Vec::new());
    let mut person = head(PERSON, NAME);
    person.picture = has_photo.then(|| image("main"));
    if has_record {
        person.linked.push(BridgeLinkedRecord {
            catalog: BridgeLookupCatalog::MusicBrainz,
            record_id: "record".into(),
            url: address("record"),
        });
    }
    fixtures.head.set(PERSON.into(), vec![Ok(Some(person))]);
    fixtures.editor.gallery.set(PERSON.into(), vec![Ok(gallery)]);
    add_person(&mut fixtures, "person-2", "Second Name", Vec::new(), Vec::new());
    let pictures = |images: &FakeImages| {
        for id in ["main", "second"] {
            let source = BridgeCoverImageSource::Library { image: image(id) };
            images.answer_picture_at_every_size(&source, Ok(Some(blank_png(64, 64))));
        }
        images.answer_source_picture(&address("commons"), blank_png(64, 64));
    };
    PersonStage::open_with(fixtures, pictures, cx)
}

/// Clicks the round picture of the page's header.
fn press_photo(stage: &mut PersonStage, cx: &TestAppContext) {
    stage.press(Role::Button, NAME, cx);
}

/// Presses `key`, whose work stays within `budget`.
fn key_within(stage: &mut PersonStage, key: &str, budget: WorkBudget, cx: &TestAppContext) {
    stage.settle(cx);
    stage.work.take();
    stage.window.shortcut(key);
    stage.settle(cx);
    budget.check(&stage.work.take()).unwrap();
}

fn says(stage: &mut PersonStage, words: &str) -> bool {
    stage.words().iter().any(|word| word == words)
}

fn has_button(stage: &mut PersonStage, name: &str) -> bool {
    let painted = stage.window.painted_elements();
    painted.iter().any(|(role, label, _)| *role == Role::Button && label == name)
}

/// The box of the picture the lightbox draws at full size.
fn drawn(stage: &mut PersonStage) -> Bounds<Pixels> {
    stage.window.visual.debug_bounds("lightbox-drawn").expect("the lightbox draws a picture")
}

#[gpui::test]
fn the_photo_opens_the_pictures_and_the_arrows_go_on_to_each_sources(cx: &mut TestAppContext) {
    let groups = vec![kept(&["main", "second"]), commons()];
    let mut stage = open(true, true, gallery(groups), cx);
    stage.click_within(Role::Button, NAME, person_lightbox_open(4), cx);
    // The call that opens the read and the read itself.
    let asked = format!("{PERSON:?}");
    assert_eq!(stage.calls("subscribe_person_gallery"), [asked.clone(), asked]);
    assert!(says(&mut stage, KEPT));
    key_within(&mut stage, "right", person_lightbox_step(), cx);
    assert!(says(&mut stage, KEPT));
    stage.window.shortcut("right");
    stage.settle(cx);
    assert!(says(&mut stage, FROM_COMMONS));
    assert!(!says(&mut stage, KEPT));
    stage.window.shortcut("right");
    stage.settle(cx);
    assert!(says(&mut stage, KEPT));
    stage.close();
}

#[gpui::test]
fn without_a_photo_a_records_pictures_open_else_words_say_none(cx: &mut TestAppContext) {
    let mut stage = open(false, true, BridgePersonGallery::Waiting, cx);
    press_photo(&mut stage, cx);
    assert!(has_button(&mut stage, "Close"));
    assert!(!says(&mut stage, "No pictures of Person Name"));

    stage.people.answer_gallery(PERSON, gallery(vec![commons()]));
    stage.settle(cx);
    assert!(says(&mut stage, FROM_COMMONS));

    stage.people.answer_gallery(PERSON, BridgePersonGallery::NoPictures);
    stage.settle(cx);
    assert!(says(&mut stage, "No pictures of Person Name"));
    stage.press(Role::Button, "Done", cx);
    assert!(!says(&mut stage, "No pictures of Person Name"));
    assert_eq!(stage.calls("subscribe_person_gallery.cancel").len(), 1);
    stage.close();
}

#[gpui::test]
fn a_person_with_no_photo_and_no_record_has_no_button(cx: &mut TestAppContext) {
    let mut stage = open(false, false, BridgePersonGallery::NoPictures, cx);
    assert!(says(&mut stage, NAME));
    assert!(!has_button(&mut stage, NAME));
    stage.close();
}

#[gpui::test]
fn with_no_picture_the_lightbox_says_why(cx: &mut TestAppContext) {
    let sources = vec![BridgeFetchedSource::Commons, BridgeFetchedSource::Discogs];
    let mut stage = open(false, true, BridgePersonGallery::Unreachable { sources }, cx);
    press_photo(&mut stage, cx);
    assert!(says(&mut stage, "bae cannot reach Wikimedia Commons or Discogs."));
    stage.people.answer_gallery(PERSON, BridgePersonGallery::DiscogsNeedsKey);
    stage.settle(cx);
    assert!(says(&mut stage, "Discogs"));
    assert!(says(&mut stage, "Needs a key"));
    stage.close();
}

#[gpui::test]
fn a_waiting_source_keeps_its_name_until_its_call_fails(cx: &mut TestAppContext) {
    let kept = kept(&["main", "second"]);
    let asked = BridgePersonGalleryGroup::Waiting { source: BridgeFetchedSource::Commons };
    let mut stage = open(true, true, gallery(vec![kept.clone(), asked]), cx);
    press_photo(&mut stage, cx);
    assert!(says(&mut stage, KEPT));
    assert!(says(&mut stage, "Wikimedia Commons"));

    // The person moved on, and the source's end leaves the picture they look at.
    stage.window.shortcut("right");
    stage.settle(cx);
    stage.people.answer_gallery(PERSON, gallery(vec![kept]));
    stage.settle(cx);
    assert!(says(&mut stage, KEPT));
    assert!(!says(&mut stage, "Wikimedia Commons"));
    stage.close();
}

#[gpui::test]
fn a_double_click_leaves_a_pictures_size(cx: &mut TestAppContext) {
    let mut stage = open(false, true, gallery(vec![commons()]), cx);
    press_photo(&mut stage, cx);
    let before = drawn(&mut stage);
    let (at, primary) = (before.center(), MouseButton::Left);
    stage.window.visual.update(|window, cx| {
        for count in 1..=2 {
            click(at, primary, Default::default(), count, window, cx);
        }
    });
    stage.settle(cx);
    assert_eq!(drawn(&mut stage), before);
    assert!(says(&mut stage, FROM_COMMONS));
    stage.close();
}

#[gpui::test]
fn closing_the_lightbox_ends_its_read(cx: &mut TestAppContext) {
    let mut stage = open(false, true, BridgePersonGallery::Waiting, cx);
    press_photo(&mut stage, cx);
    assert!(stage.calls("subscribe_person_gallery.cancel").is_empty());
    key_within(&mut stage, "escape", person_lightbox_close(), cx);
    assert!(!has_button(&mut stage, "Close"));
    assert_eq!(stage.calls("subscribe_person_gallery.cancel").len(), 1);
    stage.close();
}

#[gpui::test]
fn the_page_of_another_person_closes_the_lightbox(cx: &mut TestAppContext) {
    let mut stage = open(false, true, BridgePersonGallery::Waiting, cx);
    press_photo(&mut stage, cx);
    assert!(has_button(&mut stage, "Close"));
    stage.page.update(cx, |page, cx| page.show("person-2".into(), cx));
    stage.settle(cx);
    assert!(says(&mut stage, "Second Name"));
    assert!(!has_button(&mut stage, "Close"));
    assert_eq!(stage.calls("subscribe_person_gallery.cancel").len(), 1);
    stage.close();
}

#[gpui::test]
fn another_persons_head_closes_the_lightbox(cx: &mut TestAppContext) {
    let mut stage = open(false, true, BridgePersonGallery::Waiting, cx);
    press_photo(&mut stage, cx);
    assert!(has_button(&mut stage, "Close"));
    // The person merged into another one on another device, whose head this page's read then
    // answers with.
    stage.people.answer_head_of(PERSON, head("survivor", "Survivor"));
    stage.settle(cx);
    assert!(says(&mut stage, "Survivor"));
    assert!(!has_button(&mut stage, "Close"));
    assert_eq!(stage.calls("subscribe_person_gallery.cancel").len(), 1);
    stage.close();
}

#[gpui::test]
fn a_removed_person_closes_the_lightbox(cx: &mut TestAppContext) {
    let mut stage = open(false, true, BridgePersonGallery::Waiting, cx);
    press_photo(&mut stage, cx);
    assert!(has_button(&mut stage, "Close"));
    stage.people.remove_person(PERSON);
    stage.settle(cx);
    assert!(!has_button(&mut stage, "Close"));
    assert_eq!(stage.calls("subscribe_person_gallery.cancel").len(), 1);
    stage.close();
}
