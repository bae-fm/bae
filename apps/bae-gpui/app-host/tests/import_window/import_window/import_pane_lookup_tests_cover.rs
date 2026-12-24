//! The cover a person picks for a folder in *Change cover*, through the whole section.

use bae_gpui_app_host::{
    folder_fixtures::{picture_of, FIRST, SECOND},
    import_fixtures::candidate_summary,
};
use bae_gpui_bae_kit::{
    BridgeCoverChoice, BridgeCoverFetch, BridgeCoverGallery, BridgeCoverGalleryRequest,
    BridgeCoverGroup, BridgeCoverImageSource, BridgeCoverItemLabel, BridgeCoverKey,
    BridgeCoverSelection, BridgeCoverShown, BridgeGalleryCover, BridgeGalleryGroupKind,
    BridgeGalleryNeighbours,
};
use bae_gpui_work_budgets::{import_pane_use_cover, WorkBudget};
use gpui::TestAppContext;

use super::section_stage::SectionStage;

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
    stage.cover_reads.galleries.answer(request(None), Some(gallery("front")));
    stage.settle();

    let tile: &'static str = format!("cover-tile:{:?}", file_key("back")).leak();
    let choosing = WorkBudget::discrete("Choose a picture")
        .allow_draws(3, "GPUI draws the press, the release and the picked tile");
    stage.counted(choosing, |stage| stage.window.click(tile));
    stage.cover_reads.galleries.answer(request(Some("back")), Some(gallery("back")));
    stage.settle();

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
    assert!(calls[0].contains("back"), "{calls:?}");
    assert!(!stage.shows("cover-done"), "the sheet closes on the new cover");
    stage.finish();
}
