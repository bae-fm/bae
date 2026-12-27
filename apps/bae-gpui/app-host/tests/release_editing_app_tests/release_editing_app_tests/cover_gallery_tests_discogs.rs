//! Discogs' data notice on the Change cover sheet and its lightbox.

use bae_gpui_bae_kit::{
    bridge_discogs_data_notice, BridgeCoverChoice, BridgeCoverFetch, BridgeCoverGallery,
    BridgeCoverGroup, BridgeCoverImageType, BridgeCoverItemLabel, BridgeCoverKey, BridgeCoverShown,
    BridgeGalleryCover, BridgeGalleryGroupKind, BridgeReleaseGallery,
};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_fixtures::release_gallery::show;
use bae_gpui_work_budgets::{cover_lightbox_open, cover_press, cover_step};
use gpui::TestAppContext;

use super::cover_sheet::{
    candidate_request, discogs, end_lookup, file, gallery, open_candidate_sheet, request,
    CandidateSheet, CoverSheet, Sample,
};
use crate::{stage::close, FakeApp};

const PAGE: &str = "https://www.discogs.com/release/1";

/// A Discogs picture that is the cover, which a sheet shows as it opens.
fn discogs_cover() -> Sample {
    let mut sample = discogs("Front", BridgeCoverImageType::Front);
    sample.picture.choice = BridgeCoverChoice::Cover;
    sample
}

/// The gallery of `samples`, showing `focus`, of a release with a page on Discogs.
fn paged_gallery(samples: &[Sample], focus: &BridgeCoverKey) -> BridgeReleaseGallery {
    let mut paged = gallery(samples, focus);
    let discogs = discogs_cover().group;
    for group in paged.groups.iter_mut().filter(|group| group.kind == discogs) {
        group.discogs_page = Some(PAGE.parse().expect("a valid address"));
    }
    paged.keeps_discogs_line = true;
    show(&mut paged, focus);
    paged
}

/// The sheet over `samples`, whose release has a page on Discogs, showing the first.
async fn open_paged(samples: &[Sample]) -> CoverSheet {
    let mut sheet = CoverSheet::start(samples.to_vec(), None).await;
    let paged = paged_gallery(samples, &samples[0].picture.key);
    sheet.reads.answer(request(None), Some(paged));
    sheet.app.settle().expect("the gallery shows");
    sheet.answer_lookup();
    sheet
}

/// How many times the sheet paints the words of the notice.
fn notices(sheet: &mut CoverSheet) -> usize {
    let words = bridge_discogs_data_notice();
    sheet.opened.window.painted_words().iter().filter(|painted| **painted == words).count()
}

#[gpui::test]
async fn the_discogs_notice_opens_the_page_with_the_pictures(_cx: &mut TestAppContext) {
    let mut sheet = open_paged(&[discogs_cover(), file("front", false)]).await;
    assert_eq!(notices(&mut sheet), 2);
    let named = sheet.opened.window.painted_words().into_iter().filter(|words| words == "Discogs");
    assert_eq!(named.count(), 1, "the section's heading alone, with no source under the name");

    let section = "cover-section-discogs-data-notice-0";
    sheet.click(cover_press("a_press_on_the_section_s_discogs_notice"), section);
    let preview = "cover-preview-discogs-data-notice";
    sheet.click(cover_press("a_press_on_the_preview_s_discogs_notice"), preview);
    assert_eq!(sheet.opened.opened_pages.borrow()[..], [PAGE, PAGE]);
    sheet.finish();
}

#[gpui::test]
async fn discogs_pictures_without_a_page_have_no_notice(_cx: &mut TestAppContext) {
    let mut sheet = CoverSheet::open(vec![discogs_cover(), file("front", false)]).await;
    assert_eq!(notices(&mut sheet), 0);
    let named = sheet.opened.window.painted_words().into_iter().filter(|words| words == "Discogs");
    assert_eq!(named.count(), 2, "the section's heading and the source under the name");
    sheet.finish();
}

#[gpui::test]
async fn the_lightbox_of_a_discogs_picture_has_the_notice(_cx: &mut TestAppContext) {
    let mut sheet = open_paged(&[discogs_cover()]).await;
    sheet.click(cover_lightbox_open("a_press_views_the_discogs_picture", 1), "cover-view");

    let notice = "lightbox-discogs-data-notice";
    sheet.click(cover_press("a_press_on_the_lightbox_s_discogs_notice"), notice);
    assert_eq!(sheet.opened.opened_pages.borrow()[..], [PAGE]);
    assert!(sheet.lightbox_is_up());
    sheet.finish();
}

#[gpui::test]
async fn a_discogs_notice_that_leaves_hands_its_keys_to_the_gallery(_cx: &mut TestAppContext) {
    let samples = [discogs_cover(), file("front", false)];
    let [front, other] = samples.each_ref().map(|sample| sample.picture.key.clone());
    let mut sheet = open_paged(&samples).await;
    let preview = "cover-preview-discogs-data-notice";
    sheet.click(cover_press("a_press_on_the_discogs_notice_that_leaves"), preview);

    let reads = sheet.reads.clone();
    for (interaction, focus) in [
        ("right_from_the_discogs_notice_shows_the_file", other),
        ("right_after_the_discogs_notice_left_shows_the_cover", front),
    ] {
        let window = &mut sheet.opened.window;
        let paged = paged_gallery(&samples, &focus);
        sheet.app.counted(cover_step(interaction, 1), |app| {
            window.shortcut("right");
            reads.answer(request(Some(focus)), Some(paged));
            app.settle().expect("the gallery shows the picture");
        });
    }
    assert!(sheet.shows("1 of 2"));
    sheet.finish();
}

#[gpui::test]
async fn a_discogs_notice_keeps_its_keys_on_the_next_discogs_picture(_cx: &mut TestAppContext) {
    let samples = [discogs_cover(), discogs("Back", BridgeCoverImageType::Back)];
    let back = samples[1].picture.key.clone();
    let mut sheet = open_paged(&samples).await;
    let preview = "cover-preview-discogs-data-notice";
    sheet.click(cover_press("a_press_on_the_discogs_notice_that_stays"), preview);

    let reads = sheet.reads.clone();
    let paged = paged_gallery(&samples, &back);
    let window = &mut sheet.opened.window;
    sheet.app.counted(cover_step("right_from_the_discogs_notice_shows_the_back", 1), |app| {
        window.shortcut("right");
        reads.answer(request(Some(back)), Some(paged));
        app.settle().expect("the gallery shows the picture");
    });
    sheet.app.counted(cover_press("space_opens_the_page_again"), |_| window.press_space());
    assert!(sheet.shows("2 of 2"));
    assert_eq!(sheet.opened.opened_pages.borrow()[..], [PAGE, PAGE]);
    assert!(!sheet.lightbox_is_up());
    sheet.finish();
}

/// A folder's image and the Discogs picture that its draft chose as the cover, as a request
/// that focuses `focus` reads them.
fn candidate_gallery(focus: Option<&BridgeCoverKey>) -> BridgeCoverGallery {
    let page = Some(PAGE.parse().expect("a valid address"));
    let folder = file("front", false).picture;
    let remote = discogs_cover().picture;
    let groups = vec![
        BridgeCoverGroup {
            kind: BridgeGalleryGroupKind::ReleaseFiles,
            count: 1,
            discogs_page: None,
            pictures: vec![BridgeGalleryCover {
                key: folder.key,
                image: folder.image,
                label: BridgeCoverItemLabel::File { name: "front.png".into() },
                choice: folder.choice,
                discogs_page: None,
            }],
        },
        BridgeCoverGroup {
            kind: discogs_cover().group,
            count: 1,
            discogs_page: page.clone(),
            pictures: vec![BridgeGalleryCover {
                key: remote.key,
                image: remote.image,
                label: BridgeCoverItemLabel::File { name: "back.png".into() },
                choice: remote.choice,
                discogs_page: page,
            }],
        },
    ];
    let shown = BridgeCoverShown::of(&groups, 2, focus);
    BridgeCoverGallery {
        fetch: BridgeCoverFetch::Linked,
        groups,
        shows_strip: true,
        keeps_discogs_line: true,
        shown,
    }
}

#[gpui::test]
async fn a_candidates_discogs_pictures_have_the_notice(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let folder = file("front", false).picture;
    let images = vec![folder.image, discogs_cover().picture.image];
    let CandidateSheet { mut window, reads, lookups } =
        open_candidate_sheet(&mut app, images).await;
    reads.answer(candidate_request(None), Some(candidate_gallery(None)));
    app.settle().expect("the gallery shows");
    end_lookup(&mut app, &lookups);
    let words = bridge_discogs_data_notice();
    let painted = window.painted_words().into_iter().filter(|painted| *painted == words);
    assert_eq!(painted.count(), 2, "after the catalog's section, and under the preview");

    app.counted(cover_lightbox_open("a_press_views_a_candidate_s_discogs_picture", 2), |app| {
        window.click("cover-view");
        app.settle().expect("the lightbox opens");
    });
    assert!(window.visual.debug_bounds("lightbox-discogs-data-notice").is_some());

    // The folder's image is before the catalog's cover.
    app.counted(cover_step("left_shows_the_candidate_s_folder_image", 2), |app| {
        window.shortcut("left");
        let focus = Some(folder.key.clone());
        reads.answer(candidate_request(focus.clone()), Some(candidate_gallery(focus.as_ref())));
        app.settle().expect("the folder's image shows");
    });
    assert!(window.visual.debug_bounds("lightbox-discogs-data-notice").is_none());

    close(window);
    app.finish();
}
