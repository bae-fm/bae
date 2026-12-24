//! A glyph that carries meaning is named for a screen reader.

use bae_gpui_bae_kit::{BridgeCandidateCards, BridgeIdentifyState};
use gpui::TestAppContext;

use super::browser_stage::BrowserStage;

#[gpui::test]
async fn failed_glyphs(_cx: &mut TestAppContext) {
    let state = BridgeIdentifyState::Failed {
        run: None,
        failure_lines: None,
        narrowed_out_count: 0,
        offers_shared_album: false,
    };
    let mut stage = BrowserStage::open(state, BridgeCandidateCards { groups: Vec::new() }).await;

    stage.window.input.activate_accessibility();
    let images: Vec<_> = stage
        .window
        .input
        .read_in_order()
        .into_iter()
        .filter(|node| node["aria"]["role"] == "Image")
        .filter_map(|node| node["aria"]["label"].as_str().map(str::to_owned))
        .collect();

    assert_eq!(images, ["Failed"], "the header's glyph is named");
    stage.finish();
}
