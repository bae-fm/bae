//! The covers of the import list's rows: the table asks for those of the rows its list holds
//! before they come into view.

use bae_gpui_app_host::pictures::png;
use bae_gpui_bae_kit::{
    theme::ThemeSize, BridgeCoverImageSource, BridgeFileVersion, BridgeImportListItem,
    BridgePictureFit, BridgePictureSlot, BridgePictureTurn, BridgeTriageRow,
};
use bae_gpui_bae_kit_services::ImageStore;
use bae_gpui_fake_core::FakeImages;
use gpui::TestAppContext;

use super::table_stage::{fixtures, release_row, releases, rows_in_view, TableStage};

/// The picture in the folder of release `index`.
fn cover(index: usize) -> BridgeCoverImageSource {
    let path = format!("/library/release {index}/cover.png").into_bytes();
    BridgeCoverImageSource::Local {
        file: BridgeFileVersion { path, size: png().len() as u64, modified_at_ns: 1_000 },
    }
}

/// `count` releases' rows, each with the cover of its folder.
fn covered(count: usize) -> Vec<BridgeImportListItem> {
    (0..count)
        .map(|index| BridgeImportListItem::Candidate {
            stable_key: format!("row-{index}"),
            row: BridgeTriageRow { cover: Some(cover(index)), ..release_row(index) },
            group: None,
        })
        .collect()
}

/// A table of 200 releases whose covers the fake can answer, but that have none yet.
async fn coverless() -> TableStage {
    let table = TableStage::open(fixtures(releases(200))).await;
    for index in 0..200 {
        table.pictures.answer_picture_at_every_size(&cover(index), Ok(Some(png())));
    }
    table
}

/// The pixels a row's cover is asked for at in the table's window.
fn pixels(table: &mut TableStage) -> u32 {
    let scale = table.window.visual.update(|window, _| window.scale_factor());
    ImageStore::<FakeImages>::pixel_width(ThemeSize::ROW_ARTWORK.into(), scale)
}

/// The turn the cover of release `index` was asked in.
fn turn(table: &mut TableStage, index: usize) -> BridgePictureTurn {
    let pixels = pixels(table);
    table.pictures.picture_turn(&cover(index), pixels, BridgePictureFit::Cover)
}

/// How many times core was asked for the cover of release `index`.
fn asks(table: &mut TableStage, index: usize) -> usize {
    let slot = BridgePictureSlot { pixels: pixels(table), fit: BridgePictureFit::Cover };
    let asked = format!("{:?}, {slot:?}", cover(index));
    table.calls("picture").iter().filter(|arguments| **arguments == asked).count()
}

#[gpui::test]
async fn a_row_below_the_view_asks_for_its_cover_ahead(_cx: &mut TestAppContext) {
    let mut table = coverless().await;

    table.deliver(covered(200));

    assert_eq!(turn(&mut table, 0), BridgePictureTurn::Visible);
    assert_eq!(turn(&mut table, rows_in_view() + 1), BridgePictureTurn::Prefetch);
    table.finish();
}

#[gpui::test]
async fn a_table_drawn_again_asks_for_the_covers_of_its_rows_ahead(_cx: &mut TestAppContext) {
    let mut table = coverless().await;
    table.unmount();
    table.deliver(covered(200));

    table.mount();

    assert_eq!(turn(&mut table, rows_in_view() + 1), BridgePictureTurn::Prefetch);
    table.finish();
}

#[gpui::test]
async fn a_cached_cover_is_not_asked_for_again(_cx: &mut TestAppContext) {
    let mut table = coverless().await;
    let index = rows_in_view() + 1;
    let slot_pixels = pixels(&mut table);
    // The picture decodes on a worker thread, which `settle` waits for once it counts the
    // table's pictures. Warming drops its request when the picture is cached.
    let images = table.images.clone();
    table.app.also_await(move |_| images.unanswered_images());
    let warming = table.images.warm(cover(index).into(), slot_pixels, BridgePictureFit::Cover);
    table.app.cx.executor().spawn(warming).detach();
    table.app.settle().unwrap();

    table.deliver(covered(200));

    assert_eq!(asks(&mut table, index), 1);
    assert_eq!(asks(&mut table, index + 1), 1);
    table.finish();
}
