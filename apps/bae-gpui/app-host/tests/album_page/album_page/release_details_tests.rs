//! The Details sheet: what closes it, what it opens and what a screen reader
//! hears of it.

use bae_gpui_bae_kit::{
    BridgeCatalog, BridgeError, BridgeImageRef, BridgeLibraryImageType, BridgeReleaseRecord,
};
use bae_gpui_work_budgets::release_details_open;
use gpui::{Bounds, Pixels, TestAppContext};

use super::stage::{answering, Album, Stage};
use crate::release_details_fixtures::details;

async fn open_sheet() -> Stage {
    open_sheet_naming("Juno Vale").await
}

/// The open Details sheet of a release with `musician` on the piano.
async fn open_sheet_naming(musician: &str) -> Stage {
    let answers = answering("release-1", vec![Some(details("Low Tide Hours", musician))]);
    let mut stage = Stage::open(Album::default(), "release-1", answers).await;
    stage.window.counted(release_details_open("Open Details"), |window| {
        window.click("album-header-details")
    });
    assert!(stage.shows("sheet"));
    stage
}

#[gpui::test]
async fn details_closes_when_its_release_leaves_the_library(_cx: &mut TestAppContext) {
    let answers = answering("release-1", vec![Some(details("Low Tide Hours", "Juno Vale")), None]);
    let mut stage = Stage::open(Album::default(), "release-1", answers).await;
    stage.window.input.click("album-header-details");
    stage.window.app.cx.run_until_parked();
    assert!(stage.shows("sheet"));

    assert!(stage.window.app.host.line.hand_on("subscribe_release_details"));
    stage.window.app.cx.run_until_parked();
    assert!(stage.painted().contains(&"Juno Vale".to_owned()));

    assert!(stage.window.app.host.line.hand_on("subscribe_release_details"));
    stage.window.app.cx.run_until_parked();
    assert!(!stage.shows("sheet"));
    stage.finish();
}

/// The boxes of `musician`'s name and of the Details sheet that shows it.
async fn name_and_sheet(musician: &str) -> (Bounds<Pixels>, Bounds<Pixels>) {
    let mut stage = open_sheet_naming(musician).await;
    let visual = &mut stage.window.input.visual;
    let name = visual.debug_bounds("details-tile-0-0-0-name").expect("the name is drawn");
    let sheet = visual.debug_bounds("sheet").expect("the sheet is drawn");
    stage.finish();
    (name, sheet)
}

/// The musicians are a row that wraps, and a name wider than the row wraps inside it.
#[gpui::test]
async fn wide_item_wraps_inside_the_row(_cx: &mut TestAppContext) {
    let (one_line, _) = name_and_sheet("Juno Vale").await;
    let (wrapped, sheet) = name_and_sheet(
        "Juniper Valentina Marshwellington Harbourside Nightingale Featherstonehaugh \
         Quillfeather Brightwaterfall Thistledownsby Fernhollowmere Lanternwick Winterbottomley",
    )
    .await;
    assert!(wrapped.right() <= sheet.right(), "{wrapped:?} in {sheet:?}");
    assert!(wrapped.size.height > one_line.size.height * 2., "{wrapped:?} over {one_line:?}");
}

#[gpui::test]
async fn escape_closes_details(_cx: &mut TestAppContext) {
    let mut stage = open_sheet().await;
    stage.window.input("Escape", |window| window.shortcut("escape"));
    assert!(!stage.shows("sheet"));
    stage.finish();
}

#[gpui::test]
async fn an_answer_for_an_earlier_release_changes_no_line(_cx: &mut TestAppContext) {
    let mut answers = answering("release-1", vec![Some(details("First", "Juno Vale"))]);
    answers.set("release-2".into(), vec![Ok(Some(details("Second", "Tomas Reye")))]);
    let mut stage = Stage::open(Album::default(), "release-1", answers).await;
    // Open the first release's sheet, close it, then open the second's before
    // the first read answers.
    stage.window.input.click("album-header-details");
    stage.window.input.shortcut("escape");
    stage.open_release("release-2");
    stage.window.app.settle().unwrap();

    let painted = stage.painted();
    assert!(painted.contains(&"Tomas Reye".to_owned()), "{painted:?}");
    assert!(!painted.contains(&"Juno Vale".to_owned()), "{painted:?}");
    stage.finish();
}

#[gpui::test]
async fn a_catalog_link_opens_the_catalog_page(_cx: &mut TestAppContext) {
    let mut release = details("Low Tide Hours", "Juno Vale");
    release.head.catalogs = Some(vec![BridgeReleaseRecord {
        catalog: BridgeCatalog::MusicBrainz,
        url: "https://example.com/release".parse().expect("a valid address"),
    }]);
    let answers = answering("release-1", vec![Some(release)]);
    let mut stage = Stage::open(Album::default(), "release-1", answers).await;
    stage.window.counted(release_details_open("Open Details"), |window| {
        window.click("album-header-details")
    });
    stage
        .window
        .input("Open a catalog", |window| window.click("release-details-catalog-MusicBrainz"));
    assert_eq!(stage.opened_pages(), ["https://example.com/release"]);
    assert!(stage.shows("sheet"));
    stage.finish();
}

#[gpui::test]
async fn the_discogs_notice_opens_the_page_with_the_data(_cx: &mut TestAppContext) {
    const PAGE: &str = "https://www.discogs.com/release/1";
    let mut release = details("Low Tide Hours", "Juno Vale");
    release.head.discogs_page = Some(PAGE.parse().expect("a valid address"));
    let answers =
        answering("release-1", vec![Some(details("Low Tide Hours", "Juno Vale")), Some(release)]);
    let mut stage = Stage::open(Album::default(), "release-1", answers).await;
    stage.window.input.click("album-header-details");
    stage.window.app.cx.run_until_parked();
    assert!(stage.window.app.host.line.hand_on("subscribe_release_details"));
    stage.window.app.cx.run_until_parked();
    assert!(!stage.shows("release-details-discogs-data-notice"));

    assert!(stage.window.app.host.line.hand_on("subscribe_release_details"));
    stage.window.app.cx.run_until_parked();
    assert!(stage.painted().contains(&"Data provided by Discogs.".to_owned()));

    stage.window.input("Open the Discogs page", |window| {
        window.click("release-details-discogs-data-notice")
    });
    assert_eq!(stage.opened_pages(), [PAGE]);
    assert!(stage.shows("sheet"));
    stage.finish();
}

#[gpui::test]
async fn a_failed_read_shows_its_error_in_details(_cx: &mut TestAppContext) {
    let mut answers = answering("release-1", Vec::new());
    let failure = BridgeError::internal("The release could not be read");
    answers.set("release-1".into(), vec![Err(failure)]);
    let mut stage = Stage::open(Album::default(), "release-1", answers).await;
    stage.window.counted(release_details_open("Open Details"), |window| {
        window.click("album-header-details")
    });
    assert!(stage.shows("release-details-failure-details"));
    stage.window.input("Show the causes", |window| window.click("release-details-failure-details"));
    let painted = stage.painted();
    assert!(
        painted
            .iter()
            .any(|text| text.replace('\u{a0}', " ").contains("The release could not be read")),
        "{painted:?}"
    );
    assert!(stage.shows("sheet"));
    stage.finish();
}

#[gpui::test]
async fn a_screen_reader_hears_the_cover_the_head_the_sections_then_done(_cx: &mut TestAppContext) {
    let mut release = details("Low Tide Hours", "Juno Vale");
    release.cover = Some(BridgeImageRef {
        id: "sheet-cover".into(),
        version: "v1".into(),
        image_type: BridgeLibraryImageType::Cover,
    });
    let answers = answering("release-1", vec![Some(release)]);
    let mut stage = Stage::open(Album::default(), "release-1", answers).await;
    let budget = release_details_open("Open Details").allow_draws(
        4,
        "GPUI draws the press, the release, the release's answer and the cover's picture",
    );
    stage.window.counted(budget, |window| window.click("album-header-details"));
    stage.window.input.activate_accessibility();
    stage.window.app.settle().unwrap();
    let order: Vec<_> = stage
        .window
        .input
        .read_in_order()
        .into_iter()
        .filter_map(|node| {
            let aria = &node["aria"];
            // A reader hears a text's value and a control's name.
            let words = aria["value"].as_str().or_else(|| aria["label"].as_str())?;
            Some((aria["role"].as_str()?.to_owned(), words.to_owned()))
        })
        .collect();
    let dialog = order.iter().position(|node| *node == ("Dialog".into(), "Details".into()));
    let inside = &order[dialog.expect("the sheet is a dialog")..];
    let heard: Vec<_> = [
        ("Image", "Cover"),
        ("Label", "Low Tide Hours"),
        ("Label", "1992"),
        ("Group", "Musicians"),
        ("Link", "Juno Vale"),
        ("Label", "Piano"),
        ("Group", "Work"),
        ("Link", "Low Tide Suite"),
        ("Button", "Done"),
    ]
    .iter()
    .map(|(role, words)| {
        inside
            .iter()
            .position(|node| node.0 == *role && node.1 == *words)
            .unwrap_or_else(|| panic!("no {role} named {words}: {inside:?}"))
    })
    .collect();
    assert!(heard.windows(2).all(|pair| pair[0] < pair[1]), "{inside:?}");
    stage.finish();
}
