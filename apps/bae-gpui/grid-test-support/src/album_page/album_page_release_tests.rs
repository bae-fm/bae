//! Looking at a release from an album's page: the picker, Details and the cover.

use std::sync::Arc;

use bae_gpui_app_host::pictures;
use bae_gpui_bae_kit::{
    BridgeCoverChoice, BridgeCoverImageSource, BridgeCoverKey, BridgeGalleryGroupKind,
    BridgeImageRef, BridgeLibraryImageType, BridgePictureFit, BridgePictureName,
    BridgeReleaseGallery, BridgeReleaseGalleryRequest, BridgeReleasePicture,
    BridgeReleasePictureGroup, BridgeReleaseShown,
};
use bae_gpui_bae_kit_services::ImageContent;
use bae_gpui_bae_kit_store::AlbumDetail;
use bae_gpui_fake_core::{FakeAnswers, FakeLibrary};
use bae_gpui_work_budgets::{album_page_in_grid, album_page_sheet};
use gpui::TestAppContext;

use super::stage::{detailed, page, tracks, PageStage};
use crate::grid_fixture::Albums;

const RELEASES: [&str; 2] = ["release-4", "release-4b"];

/// The cover of release 4.
fn cover() -> BridgeImageRef {
    BridgeImageRef {
        id: "cover-4".into(),
        version: "v1".into(),
        image_type: BridgeLibraryImageType::Cover,
    }
}

/// The page of album 4 with a cover.
fn covered() -> AlbumDetail {
    let mut covered = page(4, &RELEASES, RELEASES[0]);
    covered.release.cover = Some(cover());
    covered
}

/// The gallery of release 4, whose one picture is its cover.
fn gallery() -> BridgeReleaseGallery {
    let picture = BridgeReleasePicture {
        key: BridgeCoverKey::Saved,
        image: BridgeCoverImageSource::Library { image: cover() },
        name: BridgePictureName::Cover,
        choice: BridgeCoverChoice::Cover,
    };
    BridgeReleaseGallery {
        groups: vec![BridgeReleasePictureGroup {
            kind: BridgeGalleryGroupKind::Cover,
            count: 1,
            waiting: false,
            discogs_page: None,
            pictures: vec![picture.clone()],
        }],
        pending: Vec::new(),
        catalog_linked: false,
        waiting: false,
        cover: Some(BridgeCoverKey::Saved),
        shows_strip: false,
        keeps_discogs_line: false,
        shown: Some(BridgeReleaseShown {
            picture,
            group: BridgeGalleryGroupKind::Cover,
            position: 0,
            total: 1,
            neighbours: None,
            discogs_page: None,
        }),
    }
}

/// The read of release 4's gallery, on no picture in particular.
fn gallery_request() -> BridgeReleaseGalleryRequest {
    BridgeReleaseGalleryRequest { release_id: RELEASES[0].into(), focus: None }
}

/// The page of album 4 open, over a library that `library` sets up.
async fn open(library: impl FnOnce(&mut FakeLibrary)) -> PageStage {
    let mut stage = PageStage::open(Albums::flat(6), library).await;
    stage.open_page(4, &page(4, &RELEASES, RELEASES[0]));
    stage
}

#[gpui::test]
async fn picking_a_release_shows_it(_cx: &mut TestAppContext) {
    let mut stage = open(|_| {}).await;
    let mut other = page(4, &RELEASES, RELEASES[1]);
    other.track_list = tracks(4, 1, 2);

    stage.within(album_page_in_grid("Pick a release", 1), |stage| {
        stage.grid.window.click("release-4b");
        stage.answer_page(&other);
    });

    let words = stage.words();
    assert!(words.iter().any(|word| word == "Album 4 Track 1-02"), "{words:?}");
    assert!(!words.iter().any(|word| word == "Album 4 Track 1-03"), "{words:?}");
    // One request for the page as it opened, and one for the picked release.
    let requests = stage.calls("subscribe_album_track_list.set_id");
    assert_eq!(requests.len(), 2, "{requests:?}");
    assert!(requests[1].contains("release-4b"), "{requests:?}");
    stage.finish();
}

#[gpui::test]
async fn details_opens_the_sheet(_cx: &mut TestAppContext) {
    let mut stage = open(detailed(4)).await;

    stage.within(album_page_sheet("Open Details", 1), |stage| {
        stage.grid.click("album-header-details");
    });

    let words = stage.words();
    for text in ["Album 4", "Low Tide Suite", "Done"] {
        assert!(words.iter().any(|word| word == text), "{text} is not in {words:?}");
    }
    assert_eq!(stage.calls("subscribe_release_details.set_id"), [r#""release-4""#]);
    stage.grid.click("release-details-done");
    stage.finish();
}

#[gpui::test]
async fn the_discogs_notice_opens_the_page_with_the_data(_cx: &mut TestAppContext) {
    const PAGE: &str = "https://www.discogs.com/release/1";
    let mut stage = open(|_| {}).await;
    assert!(stage.grid.bounds("album-panel-discogs-data-notice").is_none());
    let mut answered = page(4, &RELEASES, RELEASES[0]);
    answered.release.discogs_page = Some(PAGE.parse().expect("a valid address"));
    stage.answer_page(&answered);
    let words = stage.words();
    assert!(words.iter().any(|word| word == "Data provided by Discogs."), "{words:?}");

    stage.within(album_page_in_grid("Open the Discogs page", 0), |stage| {
        stage.grid.click("album-panel-discogs-data-notice");
    });

    assert_eq!(*stage.asked.borrow(), [format!("open {PAGE}")]);
    stage.finish();
}

#[gpui::test]
async fn done_closes_details(_cx: &mut TestAppContext) {
    let mut stage = open(detailed(4)).await;
    stage.grid.click("album-header-details");

    stage.within(album_page_in_grid("Done", 0), |stage| {
        stage.grid.click("release-details-done");
    });

    assert!(stage.grid.bounds("sheet").is_none());
    let words = stage.words();
    assert!(words.iter().any(|word| word == "Album 4 Track 1-01"), "{words:?}");
    stage.finish();
}

#[gpui::test]
async fn cover_opens_the_pictures(_cx: &mut TestAppContext) {
    let mut stage = PageStage::open(Albums::flat(6), |library| {
        let mut answers = FakeAnswers::default();
        answers.set(gallery_request(), vec![Ok(Some(gallery()))]);
        library.galleries = Arc::new(answers);
    })
    .await;
    let content = ImageContent::from(BridgeCoverImageSource::Library { image: cover() });
    // The panel draws the cover at 340; the lightbox asks for the sizes it steps through.
    for side in [112, 224, 340, 600, 1200, 1356] {
        stage.pictures.answer_image(
            &content,
            side,
            if side == 340 { BridgePictureFit::Cover } else { BridgePictureFit::Contain },
            Ok(Some(pictures::png())),
        );
    }
    stage.open_page(4, &covered());

    stage.within(album_page_sheet("Open the pictures", 4), |stage| {
        stage.grid.click("album-panel-cover");
    });

    assert!(stage.grid.bounds("lightbox-picture").is_some());
    assert!(stage.grid.bounds("lightbox-close").is_some());
    let asked = stage.calls("subscribe_release_gallery.set_id");
    assert_eq!(asked, [format!("{:?}", gallery_request())]);
    assert_eq!(stage.calls("refresh_release_covers"), ["release-4"]);
    stage.finish();
}
