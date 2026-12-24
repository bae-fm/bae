//! The Change cover sheet keeps its keys whatever the gallery does under them.

use bae_gpui_bae_kit::{BridgeCoverImageType, BridgeCoverKey, BridgeError, BridgeErrorCategory};
use bae_gpui_work_budgets::{cover_browse, cover_press, cover_retry, cover_step};
use gpui::{point, px, Modifiers, TestAppContext};

use super::cover_sheet::{discogs, file, gallery, request, CoverSheet, Sample};

fn offline() -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::Network, "offline")
}

/// Press Right, which shows `next`, Return, which saves it, and Esc once that save failed,
/// which closes the sheet. `arriving` is how many pictures the step brings into view.
fn keys_reach_the_sheet(sheet: &mut CoverSheet, next: &Sample, arriving: usize) {
    let key = next.picture.key.clone();
    let budget = cover_step("right_arrow_reaches_the_sheet", arriving);
    sheet.browse(budget, "right", key);
    let saved = sheet.saved.borrow().len();

    let window = &mut sheet.window;
    sheet.app.counted(cover_press("return_reaches_the_sheet"), |_| window.shortcut("enter"));
    assert_eq!(sheet.saved.borrow().len(), saved + 1, "Return saves");
    assert_eq!(sheet.saved.borrow().last(), next.picture.selection.as_ref());
    sheet.answer_save(Err(offline()));

    let window = &mut sheet.window;
    sheet.app.counted(cover_press("escape_reaches_the_sheet"), |_| window.shortcut("escape"));
    assert!(!sheet.shows("Change cover"), "Esc closes the sheet");
}

/// The catalogs' pictures arrive in sections before the folder's files, which pushes the
/// focused tile's row out of view.
#[gpui::test]
async fn sections_arriving_before_the_focused_tile_keep_the_keys(_cx: &mut TestAppContext) {
    let files: Vec<_> = (0..4).map(|place| file(&format!("scan-{place}"), place == 0)).collect();
    let mut all: Vec<_> = (0..24)
        .map(|place| discogs(&format!("discogs-{place:02}"), BridgeCoverImageType::Booklet))
        .collect();
    all.extend(files.clone());
    let mut sheet = CoverSheet::open_reading(all.clone()).await;
    sheet.samples = files.clone();
    sheet.answer(None);
    sheet.answer_lookup();
    let first = files[0].picture.key.clone();
    sheet.press_tile(cover_browse("a_press_focuses_the_first_file"), first.clone());

    sheet.samples = all.clone();
    sheet.reads.answer(request(Some(first.clone())), Some(gallery(&all, &first)));
    sheet.app.settle().expect("the catalog's pictures arrive");

    keys_reach_the_sheet(&mut sheet, &files[1], 8);
    sheet.finish();
}

/// A press on the empty space beside a row's tiles leaves the keys where they are, through the
/// row's regrouping.
#[gpui::test]
async fn a_press_beside_the_tiles_keeps_the_keys(_cx: &mut TestAppContext) {
    let samples: Vec<_> = (0..3).map(|place| file(&format!("scan-{place}"), place == 0)).collect();
    let mut sheet = CoverSheet::open_reading(samples.clone()).await;
    sheet.samples = samples[..2].to_vec();
    sheet.answer(None);
    sheet.answer_lookup();
    let second = samples[1].picture.key.clone();
    sheet.press_tile(cover_browse("a_press_focuses_the_second_tile"), second.clone());

    let tile = sheet.tile_bounds(&second);
    let beside = point(tile.right() + px(100.), tile.center().y);
    let window = &mut sheet.window;
    sheet.app.counted(cover_press("a_press_beside_the_tiles_does_nothing"), |_| {
        window.visual.simulate_click(beside, Modifiers::none())
    });

    sheet.samples = samples.clone();
    sheet.reads.answer(request(Some(second.clone())), Some(gallery(&samples, &second)));
    sheet.app.settle().expect("a third picture arrives");

    keys_reach_the_sheet(&mut sheet, &samples[2], 1);
    sheet.finish();
}

/// A save that fails after the focused tile scrolled out of view leaves it the keys.
#[gpui::test]
async fn a_failed_save_out_of_view_keeps_the_keys(_cx: &mut TestAppContext) {
    let samples: Vec<_> =
        (0..40).map(|place| file(&format!("scan-{place:02}"), place == 0)).collect();
    let mut sheet = CoverSheet::open(samples.clone()).await;
    let second = samples[1].picture.key.clone();
    sheet.press_tile(cover_browse("a_press_focuses_the_second_tile"), second);
    sheet.window.wheel(point(px(200.), px(500.)), point(0., -1200.));
    sheet.app.settle().expect("the pictures near the view arrive");

    let window = &mut sheet.window;
    sheet.app.counted(cover_press("return_starts_a_save"), |_| window.shortcut("enter"));
    assert!(sheet.shows("Saving the cover…"));
    sheet.answer_save(Err(offline()));

    // The step brings the tile's row back into view.
    keys_reach_the_sheet(&mut sheet, &samples[2], 16);
    sheet.finish();
}

/// Retry on a failed read goes with the failure, and the gallery takes the keys.
#[gpui::test]
async fn retry_on_a_failed_read_keeps_the_keys(_cx: &mut TestAppContext) {
    let samples = vec![file("front", true), file("back", false)];
    let mut sheet = CoverSheet::open_reading(samples.clone()).await;
    sheet.reads.fail(offline());
    sheet.app.settle().expect("the failure shows");

    let (reads, shown) = (sheet.reads.clone(), samples.clone());
    let window = &mut sheet.window;
    sheet.app.counted(cover_retry("retry_shows_the_gallery", 2), |app| {
        window.click("cover-read-failure-retry");
        let focus = shown[0].picture.key.clone();
        reads.answer(request(None), Some(gallery(&shown, &focus)));
        app.settle().expect("the gallery shows");
    });
    sheet.answer_lookup();

    keys_reach_the_sheet(&mut sheet, &samples[1], 0);
    sheet.finish();
}

/// Retry on a failed lookup goes with the failure, and the gallery takes the keys.
#[gpui::test]
async fn retry_on_a_failed_lookup_keeps_the_keys(_cx: &mut TestAppContext) {
    let samples = vec![file("front", true), file("back", false)];
    let mut sheet = CoverSheet::open_looking_up(samples.clone()).await;
    let answer = sheet.lookups.borrow_mut().pop().expect("a lookup runs");
    answer.try_send(Err(offline())).expect("the sheet waits for the lookup");
    sheet.app.settle().expect("the lookup ends");

    let window = &mut sheet.window;
    sheet.app.counted(cover_press("retry_looks_the_catalogs_up_again"), |_| {
        window.click("cover-lookup-failure-retry")
    });
    sheet.answer_lookup();

    keys_reach_the_sheet(&mut sheet, &samples[1], 0);
    sheet.finish();
}

/// A read that goes through again takes its notice away, Details with it, and the gallery takes
/// the keys.
#[gpui::test]
async fn a_read_that_recovers_keeps_the_keys(_cx: &mut TestAppContext) {
    let (mut sheet, samples) = with_the_causes_of_a_failed_read().await;
    close_the_causes(&mut sheet);
    sheet.answer(None);

    keys_reach_the_sheet(&mut sheet, &samples[1], 0);
    sheet.finish();
}

/// A read that goes through again under the alert of its causes leaves the gallery the keys
/// once the alert closes.
#[gpui::test]
async fn a_read_that_recovers_under_its_causes_keeps_the_keys(_cx: &mut TestAppContext) {
    let (mut sheet, samples) = with_the_causes_of_a_failed_read().await;
    sheet.answer(None);
    close_the_causes(&mut sheet);

    keys_reach_the_sheet(&mut sheet, &samples[1], 0);
    sheet.finish();
}

/// A release that leaves the library takes a failed read's Retry with it, and the gallery takes
/// the keys from it.
#[gpui::test]
async fn a_removed_release_takes_the_keys_from_retry(_cx: &mut TestAppContext) {
    let mut sheet = CoverSheet::open(vec![file("front", true), file("back", false)]).await;
    sheet.reads.fail(offline());
    sheet.app.settle().expect("the failure shows");
    tab_to(&mut sheet, "Retry");

    remove_the_release_and_close(&mut sheet, None);
    sheet.finish();
}

/// A release that leaves the library takes its tiles with it, and the gallery takes the keys
/// from the one that had them.
#[gpui::test]
async fn a_removed_release_takes_the_keys_from_a_tile(_cx: &mut TestAppContext) {
    let samples = vec![file("front", true), file("back", false)];
    let second = samples[1].picture.key.clone();
    let mut sheet = CoverSheet::open(samples).await;
    sheet.press_tile(cover_browse("a_press_focuses_the_second_tile"), second.clone());

    remove_the_release_and_close(&mut sheet, Some(second));
    sheet.finish();
}

/// Use as cover turns off while its picture saves, and keeps the keyboard until it is on again.
#[gpui::test]
async fn a_save_from_use_as_cover_keeps_the_keys(_cx: &mut TestAppContext) {
    let samples = vec![file("front", true), file("back", false), file("disc", false)];
    let second = samples[1].picture.key.clone();
    let mut sheet = CoverSheet::open(samples.clone()).await;
    sheet.browse(cover_browse("right_arrow_shows_the_second_picture"), "right", second);
    tab_to(&mut sheet, "Use as cover");

    let window = &mut sheet.window;
    sheet
        .app
        .counted(cover_press("return_on_use_as_cover_starts_a_save"), |_| window.shortcut("enter"));
    assert!(sheet.shows("Saving the cover…"));
    sheet.answer_save(Err(offline()));
    assert_eq!(focused_button(&mut sheet), "Use as cover");

    keys_reach_the_sheet(&mut sheet, &samples[2], 0);
    sheet.finish();
}

/// The read of the picture `focus` names finds the release gone, and Esc closes the sheet.
fn remove_the_release_and_close(sheet: &mut CoverSheet, focus: Option<BridgeCoverKey>) {
    let reads = sheet.reads.clone();
    sheet.app.counted(cover_press("the_release_leaves_the_library"), |app| {
        reads.answer(request(focus), None);
        app.settle().expect("the sheet says the release is gone");
    });
    assert!(sheet.says("This release"));

    let window = &mut sheet.window;
    sheet.app.counted(cover_press("escape_reaches_the_sheet"), |_| window.shortcut("escape"));
    assert!(!sheet.shows("Change cover"), "Esc closes the sheet");
}

/// Press Tab until the button `label` names has the keyboard.
fn tab_to(sheet: &mut CoverSheet, label: &str) {
    sheet.window.activate_accessibility();
    sheet.app.settle().expect("the tree draws");
    for _ in 0..12 {
        sheet.window.shortcut("tab");
        sheet.app.settle().expect("the focus moves");
        if focused_button(sheet) == label {
            return;
        }
    }
    panic!("Tab reaches no button {label}");
}

/// The label of the button with the keyboard, once accessibility reads the window.
fn focused_button(sheet: &mut CoverSheet) -> String {
    let tree = sheet.window.tree();
    let focused = tree["gpui_focus"].as_str().expect("a control takes the keyboard");
    tree["nodes"][focused]["aria"]["label"].as_str().expect("a button has a label").to_owned()
}

/// A sheet whose read failed after its gallery arrived, with the alert of the causes open, and
/// its pictures.
async fn with_the_causes_of_a_failed_read() -> (CoverSheet, Vec<Sample>) {
    let samples = vec![file("front", true), file("back", false)];
    let mut sheet = CoverSheet::open(samples.clone()).await;
    sheet.reads.fail(offline());
    sheet.app.settle().expect("the failure shows");
    let window = &mut sheet.window;
    sheet.app.counted(cover_press("details_shows_the_causes"), |_| {
        window.click("cover-read-failure-details")
    });
    (sheet, samples)
}

fn close_the_causes(sheet: &mut CoverSheet) {
    let window = &mut sheet.window;
    sheet.app.counted(cover_press("return_closes_the_causes"), |_| window.shortcut("enter"));
}
