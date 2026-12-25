use bae_gpui_bae_kit::{
    BridgeCoverImageType, BridgeError, BridgeErrorCategory, BridgePictureFit, BridgeReleaseGallery,
};
use bae_gpui_bae_kit_services::ImageContent;
use bae_gpui_services::artwork::ReadLine;
use bae_gpui_work_budgets::{
    cover_browse, cover_lightbox_close, cover_lightbox_double_press, cover_lightbox_open,
    cover_lightbox_select, cover_off_double_press, cover_press, cover_save,
};
use gpui::{
    point, size, Bounds, ClipboardItem, DevicePixels, Modifiers, MouseButton, TestAppContext,
};

use super::cover_sheet::{discogs, file, gallery, request, selects, CoverSheet, Sample};
use crate::pictures::blank_png;

#[derive(Clone, Copy, Debug)]
enum Opening {
    Preview,
    Thumbnail,
    Space,
}

fn three_pictures() -> [Sample; 3] {
    [
        discogs("Front", BridgeCoverImageType::Front),
        discogs("Booklet", BridgeCoverImageType::Booklet),
        file("scan", false),
    ]
}

/// Looking through the pictures in the lightbox saves no cover, and closing it leaves the sheet
/// with the keys on the picture the lightbox moved to, which Return then saves.
async fn browse(opening: Opening) {
    let [front, booklet, scan] = three_pictures();
    let pictures = vec![front.clone(), booklet.clone(), scan.clone()];
    let mut sheet = CoverSheet::open(pictures).await;
    let (opened, moved) = match opening {
        Opening::Thumbnail => (booklet.clone(), scan.clone()),
        _ => (front, booklet.clone()),
    };

    // The three pictures' copies and thumbnails arrive for the lightbox.
    match opening {
        Opening::Preview => {
            sheet.click(cover_lightbox_open("open_from_the_preview", 4), "cover-view")
        }
        Opening::Thumbnail => {
            sheet.press_tile(cover_browse("press_shows_the_booklet"), opened.picture.key.clone());
            sheet.double_press_tile(
                cover_lightbox_double_press("open_from_a_double_press", 4),
                &opened.picture.key,
            );
        }
        Opening::Space => sheet.press(cover_lightbox_open("open_with_space", 4), "space"),
    }
    assert!(sheet.lightbox_is_up(), "{opening:?}");

    // Return cannot save through the lightbox.
    sheet.opened.window.shortcut("enter");
    sheet.app.settle().expect("Return is handled");
    assert!(sheet.saved.borrow().is_empty(), "{opening:?}");

    sheet.browse(
        cover_browse("lightbox_arrow_shows_the_next_picture"),
        "right",
        moved.picture.key.clone(),
    );
    sheet.press(cover_lightbox_close("escape_closes_the_lightbox"), "escape");
    assert!(!sheet.lightbox_is_up(), "{opening:?}");
    assert!(sheet.shows("Change cover") && sheet.saved.borrow().is_empty(), "{opening:?}");

    sheet.opened.window.activate_accessibility();
    sheet.app.settle().expect("the tree draws");
    assert_eq!(sheet.opened.window.focused_aria()["label"], "View in lightbox", "{opening:?}");

    sheet.save(cover_save("return_saves_the_picture_browsed_to"), "enter");
    assert_eq!(sheet.saved.borrow()[0], selects(&moved), "{opening:?}");
    sheet.finish();
}

mod browse_without_saving {
    use super::*;

    #[gpui::test]
    async fn from_the_preview(_cx: &mut TestAppContext) {
        browse(Opening::Preview).await;
    }

    #[gpui::test]
    async fn from_a_thumbnail(_cx: &mut TestAppContext) {
        browse(Opening::Thumbnail).await;
    }

    #[gpui::test]
    async fn with_space(_cx: &mut TestAppContext) {
        browse(Opening::Space).await;
    }
}

/// The sheet's first keys go to the gallery, so an arrow browses it with nothing pressed first.
#[gpui::test]
async fn grid_takes_keys_on_open(_cx: &mut TestAppContext) {
    let [front, booklet, _] = three_pictures();
    let mut sheet = CoverSheet::open(vec![front, booklet.clone()]).await;

    sheet.browse(cover_browse("arrow_browses_on_open"), "right", booklet.picture.key.clone());
    sheet.save(cover_save("return_saves_after_the_arrow"), "enter");

    assert_eq!(sheet.saved.borrow()[0], selects(&booklet));
    sheet.finish();
}

/// Opening the lightbox reads each picture's thumbnail and the shown one as large as the window,
/// and cuts no tiles until a zoom.
#[gpui::test]
async fn original_image_source(_cx: &mut TestAppContext) {
    let [front, booklet, _] = three_pictures();
    let mut sheet = CoverSheet::open(vec![front, booklet]).await;
    let before = sheet.remote_reads();

    sheet.press(cover_lightbox_open("open_reads_the_originals", 3), "space");

    let after = sheet.remote_reads();
    let new: Vec<String> = after[before.len()..].to_vec();
    let asked = |name: &str, side: u32| {
        new.iter().any(|read| {
            read.contains(name) && read.ends_with(&format!("pixels: {side}, fit: Contain }}"))
        })
    };
    assert!(asked("Front", 1200), "{new:?}");
    assert!(asked("Front", 112) && asked("Booklet", 112), "{new:?}");
    assert_eq!(new.len(), 3, "{new:?}");
    assert!(sheet.calls().iter().all(|call| call != "picture_tiles"));
    sheet.finish();
}

/// A sheet asked to open on a picture shows the lightbox on it once the gallery arrives.
#[gpui::test]
async fn opens_on_the_lightbox_once_the_gallery_arrives(_cx: &mut TestAppContext) {
    let [front, booklet, scan] = three_pictures();
    let mut sheet =
        CoverSheet::start(vec![front, booklet.clone(), scan], Some(booklet.picture.key.clone()))
            .await;
    assert!(!sheet.lightbox_is_up());

    sheet.answer(Some(booklet.picture.key.clone()));

    assert!(sheet.lightbox_is_up());
    sheet.opened.window.activate_accessibility();
    sheet.app.settle().expect("the tree draws");
    assert_eq!(sheet.lightbox_shows().as_deref(), Some("Booklet"));
    sheet.finish();
}

/// A sheet asked to open on a picture waits for one, while its gallery has none yet.
#[gpui::test]
async fn opens_on_the_lightbox_once_a_picture_arrives(_cx: &mut TestAppContext) {
    let [front, booklet, _] = three_pictures();
    let asked = booklet.picture.key.clone();
    let mut sheet = CoverSheet::start(vec![front, booklet], Some(asked.clone())).await;
    let empty = emptied(&sheet);
    sheet.reads.answer(request(Some(asked.clone())), Some(empty));
    sheet.app.settle().expect("the gallery shows nothing");
    assert!(!sheet.lightbox_is_up());

    sheet.answer(Some(asked));

    assert!(sheet.lightbox_is_up());
    sheet.finish();
}

/// The gallery of `sheet` with no picture left.
fn emptied(sheet: &CoverSheet) -> BridgeReleaseGallery {
    let mut gone = gallery(&sheet.samples, &sheet.samples[0].picture.key);
    gone.groups.clear();
    gone.shown = None;
    gone.shows_strip = false;
    gone
}

/// Deliver `gallery` as the read's new value.
fn deliver(sheet: &mut CoverSheet, gallery: BridgeReleaseGallery) {
    sheet.reads.answer(request(None), Some(gallery));
    sheet.app.settle().expect("the gallery shows its new value");
}

/// A picture that leaves the gallery while its lightbox is open leaves a message, which closes
/// the lightbox.
#[gpui::test]
async fn a_picture_that_leaves_while_its_lightbox_is_open(_cx: &mut TestAppContext) {
    let [front, ..] = three_pictures();
    let mut sheet = CoverSheet::open(vec![front]).await;
    sheet.press(cover_lightbox_open("open_the_only_picture", 1), "space");
    assert!(sheet.lightbox_is_up());

    let gone = emptied(&sheet);
    deliver(&mut sheet, gone);
    assert!(sheet.shows("No cover art available"));
    assert!(sheet.lightbox_is_up());

    sheet.press(cover_lightbox_close("done_closes_the_message"), "enter");
    assert!(!sheet.lightbox_is_up());
    assert!(sheet.saved.borrow().is_empty());
    sheet.finish();
}

/// The lightbox has the keys again once a picture returns in place of its message.
#[gpui::test]
async fn a_picture_that_returns_takes_the_keys_back(_cx: &mut TestAppContext) {
    let [front, ..] = three_pictures();
    let mut sheet = CoverSheet::open(vec![front]).await;
    sheet.press(cover_lightbox_open("open_the_only_picture", 1), "space");
    let gone = emptied(&sheet);
    deliver(&mut sheet, gone);
    let back = gallery(&sheet.samples, &sheet.samples[0].picture.key);
    deliver(&mut sheet, back);
    assert!(!sheet.shows("No cover art available"));

    sheet.press(cover_lightbox_close("escape_closes_the_lightbox"), "escape");

    assert!(!sheet.lightbox_is_up());
    sheet.finish();
}

/// A picture that leaves while the alert with its failure's causes is open leaves the alert the
/// keys, so Return answers the alert and the lightbox stays.
#[gpui::test]
async fn a_picture_that_leaves_under_the_causes_alert(_cx: &mut TestAppContext) {
    let [front, ..] = three_pictures();
    let mut sheet = CoverSheet::open(vec![front.clone()]).await;
    let original = ImageContent::from(front.picture.image);
    let offline = BridgeError::diagnostic(BridgeErrorCategory::Network, "offline");
    sheet.opened.images.answer_image(&original, 1200, BridgePictureFit::Contain, Err(offline));
    sheet.press(cover_lightbox_open("open_the_only_picture", 1), "space");
    sheet.click(cover_press("details_opens_the_causes"), "lightbox-failure-details");
    assert!(sheet.has("alert-answer-0"));

    let gone = emptied(&sheet);
    deliver(&mut sheet, gone);
    sheet.press(cover_press("return_answers_the_alert"), "enter");

    assert!(!sheet.has("alert-answer-0"));
    assert!(sheet.lightbox_is_up());
    sheet.press(cover_lightbox_close("escape_closes_the_message"), "escape");
    assert!(!sheet.lightbox_is_up());
    sheet.finish();
}

/// A read of the gallery that fails while the lightbox is open closes it, so that the sheet
/// under it says why.
#[gpui::test]
async fn a_read_that_fails_closes_the_lightbox(_cx: &mut TestAppContext) {
    let [front, booklet, _] = three_pictures();
    let mut sheet = CoverSheet::open(vec![front, booklet]).await;
    sheet.press(cover_lightbox_open("open_with_space", 3), "space");

    let reads = sheet.reads.clone();
    sheet.counted(cover_press("a_failed_read_closes_the_lightbox"), |_| {
        reads.fail(BridgeError::diagnostic(BridgeErrorCategory::Network, "offline"));
    });

    assert!(!sheet.lightbox_is_up());
    assert!(sheet.has("cover-read-failure-retry"));
    sheet.finish();
}

/// A lightbox opened over a read that failed closes when the next read fails too, also one that
/// core refuses to open at once.
#[gpui::test]
async fn a_second_failed_read_closes_the_lightbox(_cx: &mut TestAppContext) {
    let [front, booklet, _] = three_pictures();
    let next = format!("{:?}", request(Some(booklet.picture.key.clone())));
    let mut sheet = CoverSheet::open(vec![front, booklet]).await;
    let offline = || BridgeError::diagnostic(BridgeErrorCategory::Network, "offline");
    sheet.reads.fail(offline());
    sheet.app.settle().expect("the read fails");
    sheet.press(cover_lightbox_open("open_over_a_failed_read", 3), "space");
    assert!(sheet.lightbox_is_up());

    sheet.reads.refuse_next_open(offline());
    sheet.press(cover_press("a_second_failed_read_closes_the_lightbox"), "right");

    assert_eq!(sheet.gallery_requests().last(), Some(&next));
    assert!(!sheet.lightbox_is_up());
    assert!(sheet.has("cover-read-failure-retry"));
    sheet.finish();
}

/// A read that fails under an alert that states a failure closes the lightbox and leaves the
/// alert the keys, which go to the preview's picture once the person answers it.
#[gpui::test]
async fn a_read_that_fails_under_an_alert_leaves_it_the_keys(_cx: &mut TestAppContext) {
    let [front, booklet, _] = three_pictures();
    let mut sheet = CoverSheet::open(vec![front, booklet]).await;
    sheet.press(cover_lightbox_open("open_with_space", 3), "space");
    let _raises = sheet.report_error("The library's disk is full.");
    assert!(sheet.has("alert-answer-0"));

    let reads = sheet.reads.clone();
    sheet.counted(cover_press("a_failed_read_under_the_alert"), |_| {
        reads.fail(BridgeError::diagnostic(BridgeErrorCategory::Network, "offline"));
    });
    assert!(!sheet.lightbox_is_up());
    sheet.press(cover_press("return_answers_the_alert"), "enter");

    assert!(!sheet.has("alert-answer-0"));
    assert!(!sheet.lightbox_is_up());
    sheet.opened.window.activate_accessibility();
    sheet.app.settle().expect("the tree draws");
    assert_eq!(sheet.opened.window.focused_aria()["label"], "View in lightbox");
    sheet.finish();
}

/// A gallery with no picture opens no lightbox.
#[gpui::test]
async fn a_gallery_without_pictures_opens_no_lightbox(_cx: &mut TestAppContext) {
    let [front, ..] = three_pictures();
    let mut sheet = CoverSheet::open(vec![front]).await;
    let gone = emptied(&sheet);
    deliver(&mut sheet, gone);

    sheet.press(cover_press("space_opens_nothing"), "space");

    assert!(!sheet.lightbox_is_up());
    sheet.finish();
}

/// A tile that is off while a cover saves opens no lightbox.
#[gpui::test]
async fn a_tile_that_is_off_opens_no_lightbox(_cx: &mut TestAppContext) {
    let [front, booklet, _] = three_pictures();
    let mut sheet = CoverSheet::open(vec![front, booklet.clone()]).await;
    sheet.press(cover_press("return_starts_a_save"), "enter");

    sheet.double_press_tile(cover_off_double_press("a_tile_that_is_off"), &booklet.picture.key);

    assert!(!sheet.lightbox_is_up());
    sheet.answer_save(Ok(()));
    sheet.finish();
}

/// The text of a raster: one line, "SIDE ONE", a quarter down it, each character a tenth of its
/// width.
fn one_line(width: u32, height: u32) -> Vec<ReadLine> {
    let character = |at: u32, character: char| {
        let (left, right) = (width * (at + 1) / 10, width * (at + 2) / 10);
        let place = Bounds::new(
            point(DevicePixels(left as i32), DevicePixels((height / 4) as i32)),
            size(DevicePixels((right - left) as i32), DevicePixels(height as i32 / 8)),
        );
        (character, place)
    };
    vec!["SIDE ONE".chars().zip(0..).map(|(c, at)| character(at, c)).collect()]
}

/// A drag across words in the gallery's lightbox selects them, and the copy shortcut copies them.
#[gpui::test]
async fn a_drag_in_the_lightbox_selects_text_and_copies_it(_cx: &mut TestAppContext) {
    let [front, ..] = three_pictures();
    let mut sheet = CoverSheet::open(vec![front.clone()]).await;
    let original = ImageContent::from(front.picture.image);
    sheet.opened.images.answer_image(
        &original,
        1200,
        BridgePictureFit::Contain,
        Ok(Some(blank_png(64, 64))),
    );
    sheet.opened.text.answer(|width, height| Ok(one_line(width, height)));
    sheet.press(cover_lightbox_open("open_the_only_picture", 1), "space");

    let shown = sheet.opened.window.visual.debug_bounds("lightbox-picture").expect("a picture");
    let character = |at: f32| {
        let down = shown.size.height * (0.25 + 1. / 16.);
        shown.origin + point(shown.size.width * (at + 1.5) / 10., down)
    };
    sheet.opened.window.visual.write_to_clipboard(ClipboardItem::new_string("Before".into()));
    sheet.counted(cover_lightbox_select("drag_selects_words"), |window| {
        let none = Modifiers::none();
        window.visual.simulate_mouse_down(character(5.), MouseButton::Left, none);
        window.visual.simulate_mouse_move(character(7.), MouseButton::Left, none);
        window.visual.simulate_mouse_up(character(7.), MouseButton::Left, none);
    });
    sheet.press(cover_press("copy_copies_the_words"), "secondary-c");

    let copied = sheet.opened.window.visual.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("ONE"));
    assert!(sheet.lightbox_is_up(), "a drag on text is not a click beside the picture");
    sheet.finish();
}
