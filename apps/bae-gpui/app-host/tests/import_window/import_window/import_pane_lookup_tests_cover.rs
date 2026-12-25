//! The cover a person picks for a folder in *Change cover*, through the whole section.

use bae_gpui_app_host::{
    folder_fixtures::{picture_of, FIRST, SECOND},
    import_fixtures::candidate_summary,
};
use bae_gpui_bae_kit::{
    BridgeCoverChoice, BridgeCoverFetch, BridgeCoverGallery, BridgeCoverGalleryRequest,
    BridgeCoverGroup, BridgeCoverImageSource, BridgeCoverItemLabel, BridgeCoverKey,
    BridgeCoverSelection, BridgeCoverShown, BridgeGalleryCover, BridgeGalleryGroupKind,
    BridgeGalleryNeighbours, BridgePictureFit, BridgePictureSlot,
};
use bae_gpui_bae_kit_services::ImageStore;
use bae_gpui_fake_core::FakeImages;
use bae_gpui_release_editing::ReleaseMetadataLayout;
use bae_gpui_work_budgets::{import_pane_use_cover, WorkBudget};
use gpui::TestAppContext;

use super::{import_pane_lookup_tests::key, section_stage::SectionStage};

fn file_key(stem: &str) -> BridgeCoverKey {
    BridgeCoverKey::File { file_id: stem.into() }
}

/// The folder's `stem` picture, which is the file of the folder at `picture`.
fn cover(stem: &str, picture: &[u8]) -> BridgeGalleryCover {
    BridgeGalleryCover {
        key: file_key(stem),
        image: BridgeCoverImageSource::Local { file: picture_of(picture) },
        label: BridgeCoverItemLabel::File { name: format!("{stem}.png") },
        choice: BridgeCoverChoice::Offered {
            selection: BridgeCoverSelection::ReleaseImage { file_id: stem.into() },
        },
    }
}

/// The folder's front and back pictures, shown on the one `focus` names.
fn gallery(focus: &str) -> BridgeCoverGallery {
    let pictures = vec![cover("front", FIRST), cover("back", SECOND)];
    let at = usize::from(focus == "back");
    let other = pictures[1 - at].key.clone();
    BridgeCoverGallery {
        fetch: BridgeCoverFetch::Linked,
        groups: vec![BridgeCoverGroup {
            kind: BridgeGalleryGroupKind::ReleaseFiles,
            count: 2,
            pictures: pictures.clone(),
        }],
        shows_strip: true,
        shown: Some(BridgeCoverShown {
            picture: pictures[at].clone(),
            group: BridgeGalleryGroupKind::ReleaseFiles,
            position: at as u32,
            total: 2,
            neighbours: Some(BridgeGalleryNeighbours { previous: other.clone(), next: other }),
        }),
    }
}

fn request(focus: Option<&str>) -> BridgeCoverGalleryRequest {
    BridgeCoverGalleryRequest { candidate_key: FIRST.to_vec(), focus: focus.map(file_key) }
}

#[gpui::test]
async fn uses_picture_as_cover(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::showing_a_draft("Northern Sound").await;
    stage.click("Change the cover", "release-editor-cover", 1);
    assert_eq!(stage.calls("refresh_candidate_covers"), [key()]);
    stage.cover_reads.galleries.answer(request(None), Some(gallery("front")));
    stage.settle();

    let tile: &'static str = format!("cover-tile:{:?}", file_key("back")).leak();
    let choosing = WorkBudget::discrete("Choose a picture")
        .allow_draws(3, "GPUI draws the press, the release and the picked tile");
    stage.counted(choosing, |stage| stage.window.click(tile));
    stage.cover_reads.galleries.answer(request(Some("back")), Some(gallery("back")));
    stage.settle();

    // The picker reads the picture at its own sizes, and the pane's cover at this one.
    let slot = BridgePictureSlot {
        pixels: ImageStore::<FakeImages>::pixel_width(ReleaseMetadataLayout::COVER_SIZE.into(), 1.),
        fit: BridgePictureFit::Cover,
    };
    let picked = BridgeCoverImageSource::Local { file: picture_of(SECOND) };
    let cover_read = format!("{picked:?}, {slot:?}");
    assert!(!stage.calls("picture").contains(&cover_read));

    let candidates = stage.candidates.clone();
    stage.counted(import_pane_use_cover(), |stage| {
        stage.window.click("cover-use");
        stage.window.visual.run_until_parked();
        let mut summary = candidate_summary("Northern Sound", "1987");
        summary.cover = Some(cover("back", SECOND).image);
        candidates.summary.answer(FIRST.to_vec(), Some(summary));
    });

    let calls = stage.calls("set_candidate_cover");
    assert_eq!(calls.len(), 1);
    assert!(calls[0].starts_with(&key()) && calls[0].contains("back"), "{calls:?}");
    assert!(stage.calls("picture").contains(&cover_read), "the pane reads the new cover");
    assert!(!stage.shows("cover-done"), "the sheet closes on the new cover");
    // The second folder's picture is two pixels across, and the pane's cover paints it.
    let well = stage.window.visual.debug_bounds("release-editor-cover").expect("the pane's cover");
    let painted = stage.window.painted_pictures().into_iter();
    let in_well = painted.filter(|(bounds, _)| well.contains(&bounds.center()));
    assert_eq!(in_well.map(|(_, pixels)| pixels).collect::<Vec<_>>(), [2]);
    stage.finish();
}
