//! The page on the grid's springs: opening, giving way to another page in its row and in
//! another row, and closing, with the window showing 60 and 120 frames a second.

use bae_gpui_bae_kit_store::AlbumDetail;
use bae_gpui_work_budgets::{
    album_page_closing_at_120_hz, album_page_closing_at_60_hz, album_page_opening_at_120_hz,
    album_page_opening_at_60_hz, album_page_replaced, WorkBudget,
};
use gpui::{Bounds, Pixels, TestAppContext};

use super::stage::{page, PageStage};
use crate::{
    grid_fixture::{height_of, Albums},
    grid_motion_frame::FAR,
};

/// What the open page and the closing one cover in each frame of a motion.
type Frames = Vec<Vec<Option<Bounds<Pixels>>>>;

/// How the window shows its motions and what they may draw.
struct Rate {
    hz: u32,
    opening: fn() -> WorkBudget,
    closing: fn() -> WorkBudget,
}

const AT_60_HZ: Rate =
    Rate { hz: 60, opening: album_page_opening_at_60_hz, closing: album_page_closing_at_60_hz };
const AT_120_HZ: Rate =
    Rate { hz: 120, opening: album_page_opening_at_120_hz, closing: album_page_closing_at_120_hz };

/// The library of forty albums, with the grid's motions running at `rate`.
async fn moving(rate: &Rate) -> PageStage {
    let mut stage = PageStage::open(Albums::flat(40), |_| {}).await;
    stage.grid.allow_motion();
    stage.grid.show_at(rate.hz);
    stage
}

fn only_page(number: usize) -> AlbumDetail {
    let release = format!("release-{number}");
    page(number, &[&release], &release)
}

/// Click the card of album `number`, answer the reads of the page that opens, if one does,
/// before any frame, and show the frames of the motion. Hold the work to `budget`, in which
/// `pages` pages draw: each at most once a draw.
fn click_card(
    stage: &mut PageStage,
    number: usize,
    opens: Option<&AlbumDetail>,
    budget: WorkBudget,
    pages: usize,
) -> Frames {
    stage.grid.work();
    let card = stage.grid.card_ids[number - 1];
    stage.grid.window.click(card);
    stage.grid.answer_before_any_frame();
    if let Some(opens) = opens {
        stage.owe_album(stage.request(), opens);
        stage.grid.answer_before_any_frame();
    }
    let frames = stage.grid.motion_frames(&["album-detail", "album-detail-closing"]);
    stage.grid.settle();
    let work = stage.grid.work();
    budget.check(&work).unwrap();
    let drawn: usize = work
        .values()
        .flat_map(|window| &window.renders)
        .filter(|(view, _)| view.contains("GpuiAlbumPanelContainer"))
        .map(|(_, instances)| instances.len())
        .sum();
    assert_eq!(drawn, pages);
    frames
}

/// The heights of the open page and of the closing one in `frame`.
fn heights(frame: &[Option<Bounds<Pixels>>]) -> (Pixels, Pixels) {
    (height_of(frame[0]), height_of(frame[1]))
}

/// Open a page, give its place to the page of the card beside it, then to one of the row
/// below, and close that one.
async fn opens_switches_and_closes(rate: Rate) {
    let mut stage = moving(&rate).await;
    let frames = click_card(&mut stage, 1, Some(&only_page(1)), (rate.opening)(), 1);
    let full = heights(frames.last().expect("the spring has frames")).0;
    assert!(heights(&frames[0]).0 < full, "the page opens on the spring");

    let frames = click_card(&mut stage, 2, Some(&only_page(2)), album_page_replaced(), 2);
    assert!(frames.iter().all(|frame| heights(frame) == (full, Pixels::ZERO)));

    let frames = click_card(&mut stage, 8, Some(&only_page(8)), (rate.opening)(), 2);
    assert!(
        frames
            .iter()
            .map(|frame| heights(frame))
            .any(|(open, closing)| { open > Pixels::ZERO && closing > Pixels::ZERO }),
        "the two pages overlap"
    );

    let frames = click_card(&mut stage, 8, None, (rate.closing)(), 1);
    assert!(heights(&frames[0]).1 > Pixels::ZERO, "the page closes on the spring");
    let last = frames.last().expect("the spring has frames");
    assert_eq!(heights(last), (Pixels::ZERO, Pixels::ZERO));
    stage.finish();
}

/// Open the page of the library's last album, below the last row and the window.
async fn opens_below_the_last_row(rate: Rate) {
    let mut stage = moving(&rate).await;
    stage.grid.scroll(FAR);
    click_card(&mut stage, 40, Some(&only_page(40)), (rate.opening)(), 1);
    stage.finish();
}

#[gpui::test]
async fn the_page_opens_switches_and_closes_at_60_hz(_cx: &mut TestAppContext) {
    opens_switches_and_closes(AT_60_HZ).await;
}

#[gpui::test]
async fn the_page_opens_switches_and_closes_at_120_hz(_cx: &mut TestAppContext) {
    opens_switches_and_closes(AT_120_HZ).await;
}

#[gpui::test]
async fn the_page_of_the_last_row_opens_at_60_hz(_cx: &mut TestAppContext) {
    opens_below_the_last_row(AT_60_HZ).await;
}

#[gpui::test]
async fn the_page_of_the_last_row_opens_at_120_hz(_cx: &mut TestAppContext) {
    opens_below_the_last_row(AT_120_HZ).await;
}
