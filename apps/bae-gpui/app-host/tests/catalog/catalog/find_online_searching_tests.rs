//! A catalog still answering a typed search can take a while, so its line spins.

use bae_gpui_bae_kit::{
    theme::ThemeSpace, BridgeLookupCatalog, BridgeLookupFailure, BridgeSearchCards,
    BridgeSearchQuery, BridgeSearchStatus, BridgeSourceSearch, BridgeSourceSearchEntry,
    BridgeTypedSearchHead,
};
use bae_gpui_fixtures::pressings;
use bae_gpui_work_budgets::scroll_search_results;
use gpui::{point, TestAppContext};

use super::browser_stage::{found, BrowserStage};
use super::two_pressings;

const SEARCH_HEADER: &str = "find-online-search";

/// The head of a typed search of both its words.
fn asked(status: BridgeSearchStatus) -> Option<BridgeTypedSearchHead> {
    Some(BridgeTypedSearchHead {
        query: BridgeSearchQuery::General {
            artist: "Artist Name".into(),
            album: "Album Title".into(),
        },
        unusable_barcode: None,
        status,
    })
}

/// MusicBrainz's answer to the search, as `state` states it.
fn musicbrainz(state: BridgeSourceSearch) -> BridgeSourceSearchEntry {
    BridgeSourceSearchEntry { source: BridgeLookupCatalog::MusicBrainz, state }
}

#[gpui::test]
async fn searching_catalog_spins(_cx: &mut TestAppContext) {
    let (state, cards) = found(two_pressings());
    let mut stage = BrowserStage::open(state, cards).await;
    stage.press("Open the search", SEARCH_HEADER);
    stage.answer_search(
        asked(BridgeSearchStatus::Searching),
        vec![musicbrainz(BridgeSourceSearch::Searching)],
    );

    assert_eq!(stage.spinners(), 1);
    assert_eq!(stage.times_painted("Searching MusicBrainz…"), 1);

    stage.answer_search(asked(BridgeSearchStatus::NoMatches), Vec::new());

    assert_eq!(stage.spinners(), 0);
    assert_eq!(stage.times_painted("Searching MusicBrainz…"), 0);
    stage.finish();
}

#[gpui::test]
async fn a_busy_musicbrainz_shows_over_a_typed_search_still_out(_cx: &mut TestAppContext) {
    let (state, cards) = found(two_pressings());
    let mut stage = BrowserStage::open(state.clone(), cards).await;
    stage.press("Open the search", SEARCH_HEADER);
    stage.answer_search(
        asked(BridgeSearchStatus::Searching),
        vec![musicbrainz(BridgeSourceSearch::Searching)],
    );

    stage.answer_busy("MusicBrainz starts to keep the search waiting", state, true);

    assert_eq!(stage.times_painted("MusicBrainz is busy. Waiting…"), 1);
    assert_eq!(stage.times_painted("Searching MusicBrainz…"), 1);
    stage.finish();
}

/// A catalog that failed a search says why in the help tag of its name.
#[gpui::test]
async fn a_failed_catalog_describes_why(_cx: &mut TestAppContext) {
    let (state, cards) = found(two_pressings());
    let mut stage = BrowserStage::open(state, cards).await;
    stage.press("Open the search", SEARCH_HEADER);
    let failure = BridgeLookupFailure::Network;
    stage.answer_search(
        asked(BridgeSearchStatus::NoMatches),
        vec![musicbrainz(BridgeSourceSearch::Failed { failure })],
    );
    stage.window.input.activate_accessibility();
    stage.window.app.settle().unwrap();

    let read = stage.window.input.read_aria();
    let name = read.iter().find(|node| node["role"] == "Label" && node["value"] == "MusicBrainz");
    let name = name.unwrap_or_else(|| panic!("the catalog's name is read: {read:#?}"));
    assert_eq!(name["description"], "Could not reach the metadata provider");
    stage.finish();
}

/// The results stand a group's gap under the form, and a catalog still searching a group's gap
/// under the results, as the Mac's list and the search's board space them.
#[gpui::test]
async fn results_and_their_source_line_are_a_group_apart(_cx: &mut TestAppContext) {
    let (state, cards) = found(two_pressings());
    let mut stage = BrowserStage::open(state, cards).await;
    stage.press("Open the search", SEARCH_HEADER);
    stage.answer_search(
        asked(BridgeSearchStatus::Searching),
        vec![musicbrainz(BridgeSourceSearch::Searching)],
    );
    let results = stage.window.input.visual.debug_bounds("find-online-search-results");
    let list = results.expect("the results show");
    let line_top = |stage: &mut BrowserStage| {
        let texts = stage.window.input.painted_texts();
        let line = texts.into_iter().find(|(words, _)| words == "Searching MusicBrainz…");
        line.expect("the catalog's line shows").1.top()
    };
    assert_eq!(line_top(&mut stage) - list.top(), ThemeSpace::GROUP);

    let rows = vec![pressings::pressing(pressings::cd())];
    let groups = vec![pressings::low_tide_hours(&["Low Tide Hours"], rows)];
    stage.answer_search_cards(BridgeSearchCards { groups });

    let row = stage.window.input.visual.debug_bounds("pressing:MusicBrainz:hr-1042-mb");
    let above = row.expect("the pressing's row shows").bottom();
    assert_eq!(line_top(&mut stage) - above, ThemeSpace::GROUP);
    stage.finish();
}

/// A long set of results is one list, which one turn of the wheel draws once.
#[gpui::test]
async fn one_scroll_step_over_the_results_draws_once(_cx: &mut TestAppContext) {
    let (state, cards) = found(two_pressings());
    let mut stage = BrowserStage::open(state, cards).await;
    stage.press("Open the search", SEARCH_HEADER);
    let rows = (0..60)
        .map(|number| {
            let id: &'static str = format!("hr-{number}").leak();
            pressings::pressing(pressings::Listed { id, catalog: id, ..pressings::cd() })
        })
        .collect();
    stage.answer_search(asked(BridgeSearchStatus::Found), Vec::new());
    let groups = vec![pressings::low_tide_hours(&["Low Tide Hours"], rows)];
    stage.answer_search_cards(BridgeSearchCards { groups });
    let results = stage.window.input.visual.debug_bounds("find-online-search-results");
    let over = results.expect("the results show").center();

    stage.window.counted(scroll_search_results("Scroll the results"), |input| {
        input.wheel(over, point(0., -3.));
    });

    stage.finish();
}

#[gpui::test]
async fn a_typed_searchs_album_has_the_discogs_notice(_cx: &mut TestAppContext) {
    const PAGE: &str = "https://www.discogs.com/release/7";
    let (state, cards) = found(two_pressings());
    let mut stage = BrowserStage::open(state, cards).await;
    stage.press("Open the search", SEARCH_HEADER);
    stage.answer_search(asked(BridgeSearchStatus::Found), Vec::new());
    let rows = vec![pressings::pressing(pressings::cd())];
    let mut group = pressings::low_tide_hours(&["Low Tide Hours"], rows);
    group.sections[0].discogs_page = Some(PAGE.parse().expect("a catalog's page is a web address"));
    stage.answer_search_cards(BridgeSearchCards { groups: vec![group] });

    assert_eq!(stage.times_painted("Data provided by Discogs."), 1);
    stage.press("Open the Discogs page", "discogs-data-notice:Low Tide Hours:0");

    assert_eq!(stage.opened_pages(), [PAGE]);
    stage.finish();
}

/// The window keeps the keys when a new answer removes the notice that has them.
#[gpui::test]
async fn the_window_takes_back_the_keys_of_a_discogs_notice_that_leaves(_cx: &mut TestAppContext) {
    let (state, cards) = found(two_pressings());
    let mut stage = BrowserStage::open(state, cards).await;
    stage.press("Open the search", SEARCH_HEADER);
    stage.answer_search(asked(BridgeSearchStatus::Found), Vec::new());
    let rows = vec![pressings::pressing(pressings::cd())];
    let mut group = pressings::low_tide_hours(&["Low Tide Hours"], rows);
    let page = "https://www.discogs.com/release/7".parse();
    group.sections[0].discogs_page = Some(page.expect("a catalog's page is a web address"));
    stage.answer_search_cards(BridgeSearchCards { groups: vec![group.clone()] });
    stage.press("Open the Discogs page", "discogs-data-notice:Low Tide Hours:0");
    stage.window.input.activate_accessibility();
    assert_eq!(stage.window.input.focused_aria()["label"], "Data provided by Discogs.");

    group.sections[0].discogs_page = None;
    stage.answer_search_cards(BridgeSearchCards { groups: vec![group] });
    stage.window.input("Tab after the notice left", |input| input.shortcut("tab"));

    let focused = stage.window.input.focused_aria();
    assert!(focused["label"].is_string(), "Tab reaches no control: {focused}");
    stage.finish();
}
