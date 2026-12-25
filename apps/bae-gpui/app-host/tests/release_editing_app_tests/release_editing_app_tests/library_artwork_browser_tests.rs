use bae_gpui_bae_kit::{
    BridgeCoverChoice, BridgeCoverImageSource, BridgeCoverImageType, BridgeCoverKey,
    BridgeGalleryGroupKind, BridgeGallerySource, BridgeImageRef, BridgeLibraryImageType,
    BridgePictureFit, BridgePictureName, BridgeReleasePicture,
};
use bae_gpui_bae_kit_services::ImageContent;
use bae_gpui_work_budgets::{
    cover_browse, cover_lightbox_close, cover_lightbox_open, cover_lightbox_update, cover_save,
};
use gpui::TestAppContext;

use super::cover_sheet::{discogs, file, gallery, request, selects, CoverSheet, Sample, RELEASE};
use crate::pictures::png;

/// Space opens the lightbox over the grid and Escape closes it. The right arrow then shows the
/// next picture without looking the covers up again, and Return saves it.
#[gpui::test]
async fn grid_saves_the_pick(_cx: &mut TestAppContext) {
    let art = discogs("Booklet", BridgeCoverImageType::Booklet);
    let mut sheet = CoverSheet::open(vec![file("front", true), art.clone()]).await;

    sheet.press(cover_lightbox_open("open_with_space", 3), "space");
    assert!(sheet.lightbox_is_up());
    sheet.press(cover_lightbox_close("escape_closes_the_lightbox"), "escape");
    assert!(!sheet.lightbox_is_up());
    assert!(sheet.shows("Change cover"));
    assert!(sheet.lookups.borrow().is_empty());

    sheet.browse(
        cover_browse("right_arrow_shows_the_next_picture"),
        "right",
        art.picture.key.clone(),
    );
    assert!(sheet.saved.borrow().is_empty());

    sheet.save(cover_save("return_saves_the_picture"), "enter");

    assert_eq!(sheet.saved.borrow()[0], selects(&art));
    assert!(!sheet.shows("Change cover"));
    assert!(sheet.lookups.borrow().is_empty(), "the lookup ran once");
    sheet.finish();
}

/// The release's saved cover at `version`.
fn saved_cover(version: &str) -> Sample {
    let image = BridgeImageRef {
        id: RELEASE.into(),
        version: version.into(),
        image_type: BridgeLibraryImageType::Cover,
    };
    let picture = BridgeReleasePicture {
        key: BridgeCoverKey::Saved,
        image: BridgeCoverImageSource::ReleaseImage {
            release_id: RELEASE.into(),
            source: BridgeGallerySource::Cover { image },
        },
        name: BridgePictureName::Cover,
        choice: BridgeCoverChoice::Cover,
    };
    Sample { picture, group: BridgeGalleryGroupKind::Cover }
}

/// A new version of the cover in the open lightbox is read, both as large as the window and as
/// its thumbnail.
#[gpui::test]
async fn updated_cover(_cx: &mut TestAppContext) {
    let art = discogs("Booklet", BridgeCoverImageType::Booklet);
    let mut sheet = CoverSheet::open(vec![saved_cover("v1"), art.clone()]).await;
    sheet.press(cover_lightbox_open("open_the_saved_cover", 3), "space");
    let before = sheet.image_reads().len();

    let updated = saved_cover("v2");
    let content = ImageContent::from(updated.picture.image.clone());
    for side in [112, 224, 600, 1200] {
        sheet.opened.images.answer_image(
            &content,
            side,
            BridgePictureFit::Contain,
            Ok(Some(png())),
        );
    }
    let samples = vec![updated, art];
    let answered = gallery(&samples, &samples[0].picture.key);
    let reads = sheet.reads.clone();
    sheet.counted(cover_lightbox_update("a_new_version_of_the_cover"), |_| {
        reads.answer(request(None), Some(answered));
    });

    let new = &sheet.image_reads()[before..];
    let asked = |side: u32| {
        let ends = format!("pixels: {side}, fit: Contain }}");
        new.iter().any(|call| call.arguments.contains("v2") && call.arguments.ends_with(&ends))
    };
    assert!(asked(1200) && asked(112), "{new:?}");
    sheet.finish();
}
