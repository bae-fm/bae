//! A catalog still answering a typed search can take a while, so its line spins.

use bae_gpui_bae_kit::{
    BridgeLookupCatalog, BridgeSearchQuery, BridgeSearchStatus, BridgeSourceSearch,
    BridgeSourceSearchEntry, BridgeTypedSearchHead,
};
use gpui::TestAppContext;

use super::browser_stage::{found, BrowserStage};
use super::two_pressings;

const SEARCH_HEADER: &str = "find-online-search";

#[gpui::test]
async fn searching_catalog_spins(_cx: &mut TestAppContext) {
    let (state, cards) = found(two_pressings());
    let mut stage = BrowserStage::open(state, cards).await;
    stage.press("Open the search", SEARCH_HEADER);
    let asked = |status| {
        Some(BridgeTypedSearchHead {
            query: BridgeSearchQuery::General {
                artist: "Artist Name".into(),
                album: "Album Title".into(),
            },
            unusable_barcode: None,
            status,
        })
    };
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
