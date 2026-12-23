//! What the sheet reads while the person browses, scrolls and closes it.

use bae_gpui_bae_kit::BridgeCoverImageType;
use bae_gpui_work_budgets::{cover_browse, cover_press, cover_scroll, WorkBudget};
use gpui::{point, px, size, TestAppContext};

use super::cover_sheet::{discogs, file, gallery, request, CoverSheet};

/// A second press before the first's gallery arrives: only the later picture shows.
#[gpui::test]
async fn a_quick_change_ends_the_earlier_read(_cx: &mut TestAppContext) {
    let back = discogs("Back", BridgeCoverImageType::Back);
    let booklet = discogs("Booklet", BridgeCoverImageType::Booklet);
    let samples = vec![file("front", true), back.clone(), booklet.clone()];
    let mut sheet = CoverSheet::open(samples.clone()).await;

    sheet.window.click("cover-tile:Remote { url: \"https://images.example/Back.png\" }");
    sheet.window.click("cover-tile:Remote { url: \"https://images.example/Booklet.png\" }");
    let earlier = back.picture.key.clone();
    let later = booklet.picture.key.clone();
    sheet.reads.answer(request(Some(earlier.clone())), Some(gallery(&samples, &earlier)));
    sheet.answer(Some(later));

    let window = &mut sheet.window;
    sheet.app.counted(cover_press("return_saves_the_later_picture"), |_| window.shortcut("enter"));
    assert_eq!(Some(&sheet.saved.borrow()[0]), booklet.picture.selection.as_ref());
    sheet.finish();
}

/// The list asks for the pictures near the view alone.
#[gpui::test]
async fn a_scroll_loads_the_pictures_near_the_view(_cx: &mut TestAppContext) {
    let samples = (0..40).map(|place| file(&format!("scan-{place:02}"), place == 0)).collect();
    let mut sheet = CoverSheet::open(samples).await;
    let asked = |sheet: &CoverSheet, id: &str| {
        sheet.image_reads().iter().any(|read| read.arguments.contains(id))
    };
    assert!(asked(&sheet, "scan-00"));
    assert!(!asked(&sheet, "scan-24"));

    // The wheel brings one row of four into view, and the list lays out the row after it.
    let budget = cover_scroll("a_scroll_shows_later_pictures", 8);
    let window = &mut sheet.window;
    sheet.app.counted(budget, |_| window.wheel(point(px(200.), px(500.)), point(0., -200.)));

    assert!(asked(&sheet, "scan-24"));
    assert!(!asked(&sheet, "scan-28"));
    sheet.finish();
}

/// A narrower window puts fewer tiles in a row, and the picture at the top of the list stays
/// there.
#[gpui::test]
async fn a_narrower_window_keeps_the_top_picture_in_view(_cx: &mut TestAppContext) {
    let samples = (0..40).map(|place| file(&format!("scan-{place:02}"), place == 0)).collect();
    let mut sheet = CoverSheet::open(samples).await;
    sheet.window.wheel(point(px(200.), px(500.)), point(0., -250.));
    sheet.app.settle().expect("the pictures near the view arrive");
    // Four tiles to a row: the row of scan-04 is at the top.
    assert!(!sheet.shows("scan-03.png"));
    assert!(sheet.shows("scan-04.png"));

    let budget = WorkBudget::discrete("a_narrower_window_regroups_the_rows")
        .allow_draws(1, "A resize draws the window once");
    let window = &mut sheet.window;
    sheet.app.counted(budget, |_| window.resize(size(px(900.), px(900.))));

    // Three to a row: scan-04 is in the row that starts with scan-03.
    assert!(!sheet.shows("scan-02.png"));
    assert!(sheet.shows("scan-03.png"));
    assert!(sheet.shows("scan-04.png"));
    sheet.finish();
}

/// A sheet closed while it looks the catalogs up: the lookup ends with it, and no alert shows.
#[gpui::test]
async fn closing_during_a_refresh_changes_nothing_later(_cx: &mut TestAppContext) {
    let mut sheet = CoverSheet::open_looking_up(vec![file("front", true)]).await;
    let window = &mut sheet.window;
    sheet.app.counted(cover_press("done_closes_the_sheet"), |_| window.click("cover-done"));
    assert!(!sheet.shows("Change cover"));

    let answer = sheet.lookups.borrow_mut().pop().expect("a lookup runs");
    assert!(answer.try_send(Ok(())).is_err(), "the closed sheet dropped its lookup");
    sheet.app.settle().expect("nothing answers the closed sheet");
    assert_eq!(sheet.shown_error(), None);
    assert!(sheet.saved.borrow().is_empty());
    sheet.finish();
}

/// Left and Right walk the pictures core names, and browsing saves no cover.
#[gpui::test]
async fn arrows_browse_without_saving(_cx: &mut TestAppContext) {
    let back = discogs("Back", BridgeCoverImageType::Back);
    let samples = vec![file("front", true), back.clone()];
    let mut sheet = CoverSheet::open(samples.clone()).await;

    sheet.browse(cover_browse("right_arrow_shows_the_back"), "right", back.picture.key.clone());
    assert!(sheet.shows("2 of 2"));
    sheet.browse(
        cover_browse("left_arrow_shows_the_front"),
        "left",
        samples[0].picture.key.clone(),
    );
    assert!(sheet.shows("1 of 2"));
    assert!(sheet.saved.borrow().is_empty());
    sheet.finish();
}
