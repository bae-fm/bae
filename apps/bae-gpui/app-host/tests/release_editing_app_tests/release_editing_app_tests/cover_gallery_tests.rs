//! What the sheet reads while the person browses, scrolls and closes it.

use std::rc::Rc;

use bae_gpui_app_host::component_window::takes_clicks;
use bae_gpui_bae_kit::{
    BridgeCoverFetch, BridgeCoverGallery, BridgeCoverGalleryRequest, BridgeCoverGroup,
    BridgeCoverImageType, BridgeCoverItemLabel, BridgeCoverKey, BridgeCoverShown, BridgeError,
    BridgeErrorCategory, BridgeGalleryCover, BridgeGalleryGroupKind, BridgeLookupFailure,
    BridgePictureName, BridgeReleaseGallery,
};
use bae_gpui_fake_core::{FakeBridgeHost, FakeDetailAnswers};
use bae_gpui_import_confirmation::CoverSheetParts;
use bae_gpui_services::cover_gallery_state::CoverGalleryOwner;
use bae_gpui_work_budgets::{
    cover_browse, cover_press, cover_retry, cover_save, cover_scroll, cover_step, WorkBudget,
};
use gpui::{point, px, size, Modifiers, MouseButton, TestAppContext};

use super::cover_sheet::{
    discogs, end_lookup, file, gallery, held, open_sheet, request, selects, Calls, CoverSheet,
};
use crate::{stage::close, FakeApp};

/// A second press before the first's gallery arrives: only the later picture shows.
#[gpui::test]
async fn a_quick_change_ends_the_earlier_read(_cx: &mut TestAppContext) {
    let back = discogs("Back", BridgeCoverImageType::Back);
    let booklet = discogs("Booklet", BridgeCoverImageType::Booklet);
    let samples = vec![file("front", true), back.clone(), booklet.clone()];
    let mut sheet = CoverSheet::open(samples.clone()).await;

    let earlier = back.picture.key.clone();
    let later = booklet.picture.key.clone();
    let window = &mut sheet.opened.window;
    sheet.app.counted(cover_press("a_press_on_a_tile_asks_for_its_picture"), |_| {
        window.click(format!("cover-tile:{earlier:?}").leak());
    });
    sheet.app.counted(cover_press("a_second_press_asks_for_the_later_picture"), |_| {
        window.click(format!("cover-tile:{later:?}").leak());
    });
    let reads = sheet.reads.clone();
    sheet.app.counted(cover_press("the_earlier_gallery_arrives_late"), |app| {
        reads.answer(request(Some(earlier.clone())), Some(gallery(&samples, &earlier)));
        app.settle().expect("the earlier gallery arrives");
    });
    assert!(sheet.shows("1 of 3"), "the earlier gallery is not shown");
    sheet.app.counted(cover_browse("the_later_gallery_arrives"), |app| {
        reads.answer(request(Some(later.clone())), Some(gallery(&samples, &later)));
        app.settle().expect("the later gallery arrives");
    });
    assert!(sheet.shows("3 of 3"));

    sheet.save(cover_save("return_saves_the_later_picture"), "enter");
    assert_eq!(sheet.saved.borrow()[0], selects(&booklet));
    sheet.finish();
}

/// While a save runs, Done waits and the arrows do nothing. A save that fails leaves the picture
/// in the preview with its reason, and one that goes through closes the sheet.
#[gpui::test]
async fn a_save_holds_the_sheet_until_it_ends(_cx: &mut TestAppContext) {
    let back = discogs("Back", BridgeCoverImageType::Back);
    let mut sheet = CoverSheet::open(vec![back.clone(), file("front", true)]).await;

    let window = &mut sheet.opened.window;
    sheet.app.counted(cover_press("return_starts_a_save"), |_| window.shortcut("enter"));
    assert!(sheet.shows("Saving the cover…"));

    let asked = sheet.gallery_requests();
    let window = &mut sheet.opened.window;
    let held = WorkBudget::discrete("keys_and_done_do_nothing_during_a_save");
    sheet.app.counted(held, |_| {
        window.shortcut("left");
        window.shortcut("right");
        window.click("cover-done");
    });
    assert!(sheet.shows("Change cover"));
    assert!(sheet.shows("1 of 2"));
    assert_eq!(sheet.gallery_requests(), asked);

    let offline = BridgeError::diagnostic(BridgeErrorCategory::Network, "offline");
    sheet.answer_save(Err(offline));
    assert!(sheet.shows("1 of 2"));
    assert!(!sheet.shows("Saving the cover…"));
    assert!(sheet.says("Could not change the cover"));

    sheet.save(cover_save("a_second_save_closes_the_sheet"), "enter");
    assert!(!sheet.shows("Change cover"));
    assert_eq!(sheet.saved.borrow().len(), 2);
    sheet.finish();
}

/// A read that fails after a save failed says why beside the save's reason, with Retry, and
/// the arrow that asked for the picture asks for it again.
#[gpui::test]
async fn a_read_that_fails_after_a_save_can_be_made_again(_cx: &mut TestAppContext) {
    let samples = vec![file("front", true), file("back", false)];
    let front = samples[0].picture.key.clone();
    let back = samples[1].picture.key.clone();
    let mut sheet = CoverSheet::open(samples).await;
    sheet.press_tile(cover_browse("a_press_on_the_back_shows_it"), back.clone());
    let window = &mut sheet.opened.window;
    sheet.app.counted(cover_press("return_starts_a_save"), |_| window.shortcut("enter"));
    let offline = BridgeError::diagnostic(BridgeErrorCategory::Network, "offline");
    sheet.answer_save(Err(offline.clone()));

    let reads = sheet.reads.clone();
    let window = &mut sheet.opened.window;
    sheet.app.counted(cover_press("right_arrow_asks_for_the_front"), |app| {
        window.shortcut("right");
        reads.fail(offline);
        app.settle().expect("the failure shows");
    });
    assert!(sheet.says("Could not change the cover"));
    assert!(sheet.says("Could not reach the cloud"));
    let retry = sheet
        .opened
        .window
        .visual
        .debug_bounds("cover-read-failure-retry")
        .expect("Retry is drawn");

    // A press that ends off Retry leaves the keyboard on it, and the notice goes with the
    // read that the arrow makes again.
    let window = &mut sheet.opened.window;
    sheet.app.counted(WorkBudget::discrete("a_press_off_retry_does_nothing"), |_| {
        window.visual.simulate_mouse_down(retry.center(), MouseButton::Left, Modifiers::none());
        window.visual.simulate_mouse_up(
            point(px(0.), px(0.)),
            MouseButton::Left,
            Modifiers::none(),
        );
    });
    sheet.browse(cover_browse("right_arrow_asks_for_the_front_again"), "right", front);
    assert!(sheet.shows("1 of 2"));
    assert!(!sheet.says("Could not reach the cloud"));
    sheet.browse(cover_browse("right_arrow_still_reaches_the_sheet"), "right", back);
    assert!(sheet.shows("2 of 2"));
    sheet.finish();
}

/// A tile that has the keyboard keeps it after it scrolls out of view.
#[gpui::test]
async fn a_focused_tile_keeps_the_keys_out_of_view(_cx: &mut TestAppContext) {
    let samples: Vec<_> =
        (0..40).map(|place| file(&format!("scan-{place:02}"), place == 0)).collect();
    let first = samples[0].picture.key.clone();
    let second = samples[1].picture.key.clone();
    let mut sheet = CoverSheet::open(samples).await;
    sheet.press_tile(cover_press("a_press_focuses_the_first_tile"), first);
    sheet.opened.window.wheel(point(px(200.), px(500.)), point(0., -1200.));
    sheet.app.settle().expect("the pictures near the view arrive");

    // The step brings the tile's row back into view.
    sheet.browse(cover_step("right_arrow_steps_from_a_tile_out_of_view", 16), "right", second);
    assert!(sheet.shows("2 of 40"));
    sheet.finish();
}

/// A step to a tile whose row is partly under the heading at the top scrolls the row out from
/// under it.
#[gpui::test]
async fn a_step_brings_a_tile_out_from_under_the_heading(_cx: &mut TestAppContext) {
    let samples: Vec<_> =
        (0..40).map(|place| file(&format!("scan-{place:02}"), place == 0)).collect();
    let [first, fifth, eighth, ninth] =
        [0, 4, 7, 8].map(|place: usize| samples[place].picture.key.clone());
    let mut sheet = CoverSheet::open(samples).await;
    let below_heading = sheet.tile_bounds(&first).top();
    let under_heading = px(20.);
    let row = sheet.tile_bounds(&fifth).top() - below_heading;
    sheet.press_tile(cover_browse("a_press_focuses_the_third_row"), ninth);
    // The second row of four ends up partly under the heading, with a sliver of the first row
    // above it. A line of the wheel scrolls the list 20 pixels.
    let lines = f32::from(row + under_heading) / 20.;
    sheet.opened.window.wheel(point(px(200.), px(500.)), point(0., -lines));
    sheet.app.settle().expect("the pictures near the view arrive");
    assert_eq!(sheet.tile_bounds(&fifth).top(), below_heading - under_heading);

    sheet.browse(cover_step("left_arrow_steps_under_the_heading", 1), "left", eighth.clone());

    assert!(sheet.shows("8 of 40"));
    assert!(sheet.tile_bounds(&eighth).top() >= below_heading);
    sheet.finish();
}

/// Left on the first picture goes round to the last, whose tile takes the keyboard and comes
/// into view.
#[gpui::test]
async fn the_arrows_go_round_a_long_gallery(_cx: &mut TestAppContext) {
    let samples: Vec<_> =
        (0..40).map(|place| file(&format!("scan-{place:02}"), place == 0)).collect();
    let keys: Vec<_> = samples.iter().map(|sample| sample.picture.key.clone()).collect();
    let mut sheet = CoverSheet::open(samples).await;
    sheet.press_tile(cover_press("a_press_focuses_the_first_tile"), keys[0].clone());

    sheet.browse(cover_step("left_arrow_goes_round_to_the_end", 21), "left", keys[39].clone());
    assert!(sheet.shows("40 of 40"));
    // The tile of the last picture is drawn: its name shows beside the preview's.
    let names = sheet.opened.window.painted_words();
    assert_eq!(names.iter().filter(|name| *name == "scan-39.png").count(), 2, "{names:?}");
    sheet.browse(cover_browse("left_arrow_steps_back_from_the_end"), "left", keys[38].clone());
    assert!(sheet.shows("39 of 40"));
    sheet.finish();
}

/// A first read that failed says so in the gallery's place, and Retry reads again.
#[gpui::test]
async fn retry_reads_a_failed_gallery_again(_cx: &mut TestAppContext) {
    let mut sheet = CoverSheet::open_reading(vec![file("front", true)]).await;
    sheet.reads.fail(BridgeError::diagnostic(BridgeErrorCategory::Network, "offline"));
    sheet.app.settle().expect("the failure shows");
    assert!(sheet.says("Could not reach the cloud"));
    assert!(!sheet.shows("Use as cover"));

    let (reads, samples) = (sheet.reads.clone(), sheet.samples.clone());
    let window = &mut sheet.opened.window;
    sheet.app.counted(cover_retry("retry_shows_the_gallery", 1), |app| {
        window.click("cover-read-failure-retry");
        let focus = samples[0].picture.key.clone();
        reads.answer(request(None), Some(gallery(&samples, &focus)));
        app.settle().expect("the gallery shows");
    });
    assert!(sheet.shows("1 of 1"));
    sheet.finish();
}

/// A lookup that fails says why even where the lookup before it found no link.
#[gpui::test]
async fn shows_a_failed_lookup(_cx: &mut TestAppContext) {
    let samples = vec![file("front", true)];
    let mut sheet = CoverSheet::open_reading(samples.clone()).await;
    let mut unlinked = gallery(&samples, &samples[0].picture.key);
    unlinked.catalog_linked = false;
    sheet.reads.answer(request(None), Some(unlinked));
    sheet.app.settle().expect("the gallery shows");
    assert!(sheet.shows("No linked release"));

    let answer = sheet.lookups.borrow_mut().pop().expect("a lookup runs");
    let unreached = BridgeErrorCategory::CatalogLookupFailed {
        catalog: "Discogs".into(),
        failure: BridgeLookupFailure::Network,
    };
    let offline = BridgeError::diagnostic(unreached, "offline");
    answer.try_send(Err(offline)).expect("the sheet waits for the lookup");
    sheet.app.settle().expect("the lookup ends");
    assert!(sheet.says("Failed to load covers: Could not reach Discogs."));
    assert!(!sheet.shows("No linked release"));
    sheet.finish();
}

/// With no picture to save, Use as cover is off.
#[gpui::test]
async fn keeps_use_as_cover_with_no_picture(_cx: &mut TestAppContext) {
    let mut sheet = CoverSheet::open_reading(Vec::new()).await;
    let empty = BridgeReleaseGallery {
        groups: Vec::new(),
        pending: Vec::new(),
        catalog_linked: true,
        waiting: false,
        cover: None,
        shows_strip: false,
        keeps_discogs_line: false,
        shown: None,
    };
    sheet.reads.answer(request(None), Some(empty));
    sheet.answer_lookup();
    assert!(sheet.shows("No cover art available"));
    assert!(sheet.shows("Use as cover"));

    let window = &mut sheet.opened.window;
    let off = WorkBudget::discrete("use_as_cover_is_off");
    sheet.app.counted(off, |_| window.click("cover-use"));
    assert!(sheet.saved.borrow().is_empty());
    sheet.finish();
}

/// With one picture there is no other to step to, so Previous image and Next image are off.
#[gpui::test]
async fn the_steps_are_off_with_one_picture(_cx: &mut TestAppContext) {
    let mut sheet = CoverSheet::open(vec![file("front", true)]).await;
    sheet.opened.window.activate_accessibility();
    sheet.app.settle().expect("the tree draws");
    for label in ["Previous image", "Next image"] {
        let node = sheet.opened.window.accessible_node("Button", label);
        assert!(!takes_clicks(&node), "{node}");
    }

    let asked = sheet.gallery_requests();
    sheet.click(WorkBudget::discrete("the_step_back_is_off"), "cover-previous");
    sheet.click(WorkBudget::discrete("the_step_on_is_off"), "cover-next");
    assert_eq!(sheet.gallery_requests(), asked);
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
    let window = &mut sheet.opened.window;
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
    sheet.opened.window.wheel(point(px(200.), px(500.)), point(0., -250.));
    sheet.app.settle().expect("the pictures near the view arrive");
    // Four tiles to a row: the row of scan-04 is at the top.
    assert!(!sheet.shows("scan-03.png"));
    assert!(sheet.shows("scan-04.png"));

    let budget = WorkBudget::resize("a_narrower_window_regroups_the_rows");
    let window = &mut sheet.opened.window;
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
    let window = &mut sheet.opened.window;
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

/// From right to left, Left shows the picture after the one in view and Right the one before it.
#[gpui::test]
async fn left_shows_the_next_cover_from_right_to_left(_cx: &mut TestAppContext) {
    let back = discogs("Back", BridgeCoverImageType::Back);
    let booklet = discogs("Booklet", BridgeCoverImageType::Booklet);
    // The arrows wrap around the ends, so two pictures would not tell them apart.
    let samples = vec![file("front", true), back.clone(), booklet];
    let mut sheet = CoverSheet::open_in("he", samples.clone()).await;
    let asked = |key: &BridgeCoverKey| format!("{:?}", request(Some(key.clone())));
    let front = &samples[0].picture.key;

    let next = cover_browse("left_arrow_shows_the_back_from_right_to_left");
    sheet.browse(next, "left", back.picture.key.clone());
    assert_eq!(sheet.gallery_requests().last(), Some(&asked(&back.picture.key)));
    assert!(sheet.shows("2 מתוך 3"));
    let previous = cover_browse("right_arrow_shows_the_front_from_right_to_left");
    sheet.browse(previous, "right", front.clone());
    assert_eq!(sheet.gallery_requests().last(), Some(&asked(front)));
    assert!(sheet.shows("1 מתוך 3"));
    let again = cover_browse("left_arrow_shows_the_back_again_from_right_to_left");
    sheet.browse(again, "left", back.picture.key.clone());
    assert!(sheet.shows("2 מתוך 3"));

    sheet.save(cover_save("return_saves_the_picture_left_showed"), "enter");
    assert_eq!(sheet.saved.borrow()[..], [selects(&back)]);
    sheet.finish();
}

/// A picture from the audio's tags says under its name how many files have it.
#[gpui::test]
async fn tile_reads_its_count_line(_cx: &mut TestAppContext) {
    let mut embedded = file("back", false);
    embedded.picture.name =
        BridgePictureName::Embedded { picture_type: BridgeCoverImageType::Back, file_count: 12 };
    let mut sheet = CoverSheet::open(vec![file("front", true), embedded]).await;
    sheet.opened.window.activate_accessibility();
    sheet.app.settle().expect("the tree is read");
    let tile = sheet.opened.window.accessible_node("Button", "Back");
    assert_eq!(tile["aria"]["description"], "12 files", "{tile}");
    sheet.finish();
}

/// The gallery of a folder with a front and a back picture, whose draft chose `cover`, as a
/// request that focuses no picture reads it.
fn folder_gallery(cover: &str) -> BridgeCoverGallery {
    let pictures = ["front", "back"].map(|id| {
        let sample = file(id, id == cover).picture;
        BridgeGalleryCover {
            key: sample.key,
            image: sample.image,
            label: BridgeCoverItemLabel::File { name: format!("{id}.png") },
            choice: sample.choice,
            discogs_page: None,
        }
    });
    let groups = vec![BridgeCoverGroup {
        kind: BridgeGalleryGroupKind::ReleaseFiles,
        count: 2,
        discogs_page: None,
        pictures: pictures.to_vec(),
    }];
    let shown = BridgeCoverShown::of(&groups, 2, None);
    BridgeCoverGallery {
        fetch: BridgeCoverFetch::Linked,
        groups,
        shows_strip: true,
        keeps_discogs_line: false,
        shown,
    }
}

/// A folder's cover that changes while the sheet is open moves the Cover chip to the new cover,
/// which Use as cover then can't pick.
#[gpui::test]
async fn follows_a_cover_change(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let line = app.host.line.clone();
    let reads = Rc::new(FakeDetailAnswers::default());
    let asked = BridgeCoverGalleryRequest { candidate_key: b"candidate".to_vec(), focus: None };
    let open = {
        let (reads, line) = (reads.clone(), line.clone());
        move |request| reads.open(&line, "subscribe_cover_gallery", request)
    };
    let lookups = Calls::default();
    let refresh = {
        let lookups = lookups.clone();
        move || held(&lookups)
    };
    let parts = CoverSheetParts {
        owner: CoverGalleryOwner::Candidate {
            key: asked.candidate_key.clone(),
            open: Rc::new(open),
        },
        refresh: Rc::new(refresh),
        find_release: None,
        opens_on: None,
        save: Rc::new(|_, _, _| unreachable!("Use as cover is off on the folder's cover")),
    };
    let images = ["front", "back"].map(|id| file(id, false).picture.image).to_vec();
    let mut window = open_sheet(&mut app, "en-US", images, parts).await.window;
    window.activate_accessibility();
    reads.answer(asked.clone(), Some(folder_gallery("front")));
    app.settle().expect("the gallery shows");
    end_lookup(&mut app, &lookups);
    window.accessible_node("Button", "front.png, Cover");
    window.accessible_node("Button", "back.png");

    reads.answer(asked, Some(folder_gallery("back")));
    app.settle().expect("the changed cover shows");
    window.accessible_node("Button", "front.png");
    window.accessible_node("Button", "back.png, Cover");
    let unusable = WorkBudget::discrete("return_on_a_folder_s_cover_does_nothing");
    app.counted(unusable, |_| window.shortcut("enter"));

    close(window);
    app.finish();
}
