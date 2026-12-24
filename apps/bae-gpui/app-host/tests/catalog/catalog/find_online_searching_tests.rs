//! A catalog still answering a typed search can take a while, so its line spins.

use bae_gpui_bae_kit::{
    BridgeLookupCatalog, BridgeSearchCards, BridgeSearchQuery, BridgeSearchStatus,
    BridgeSourceSearch, BridgeSourceSearchEntry, BridgeTypedSearchHead,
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

#[gpui::test]
async fn searching_catalog_spins(_cx: &mut TestAppContext) {
    let (state, cards) = found(two_pressings());
    let mut stage = BrowserStage::open(state, cards).await;
    stage.press("Open the search", SEARCH_HEADER);
    let source =
        |state| BridgeSourceSearchEntry { source: BridgeLookupCatalog::MusicBrainz, state };

    stage.answer_search(
        asked(BridgeSearchStatus::Searching),
        vec![source(BridgeSourceSearch::Searching)],
    );

    assert_eq!(stage.spinners(), 1);
    assert_eq!(stage.times_painted("Searching MusicBrainz…"), 1);

    stage.answer_search(
        asked(BridgeSearchStatus::NoMatches),
        vec![source(BridgeSourceSearch::Done { count: 0 })],
    );

    assert_eq!(stage.spinners(), 0);
    assert_eq!(stage.times_painted("Searching MusicBrainz…"), 0);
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
