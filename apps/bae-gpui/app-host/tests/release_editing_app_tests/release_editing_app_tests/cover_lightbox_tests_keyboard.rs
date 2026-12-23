use bae_gpui_bae_kit::BridgeCoverImageType;
use gpui::TestAppContext;

use super::cover_sheet::{discogs, CoverSheet};

/// Tab stops only at named buttons.
#[gpui::test]
async fn closed_tab_stops_are_named(_cx: &mut TestAppContext) {
    let front = discogs("Front", BridgeCoverImageType::Front);
    let back = discogs("Back", BridgeCoverImageType::Back);
    let mut sheet = CoverSheet::open(vec![front, back]).await;
    sheet.window.activate_accessibility();
    sheet.app.settle().expect("the tree draws");

    let mut stops = Vec::new();
    for _ in 0..12 {
        sheet.window.shortcut("tab");
        sheet.app.settle().expect("the focus moves");
        let tree = sheet.window.tree();
        let focused = tree["gpui_focus"].as_str().expect("a control takes the keyboard");
        let node = &tree["nodes"][focused]["aria"];
        let role = node["role"].as_str().expect("a focused node has a role");
        let label = node["label"].as_str().unwrap_or_default().to_owned();
        assert!(role.ends_with("Button") && !label.is_empty(), "{role} {label}: {tree}");
        stops.push(label);
    }

    // The tiles, the steps, Use as cover and Done, round and round.
    let round = ["Front", "Back", "Previous image", "Next image", "Use as cover", "Done"];
    let first = stops.iter().position(|stop| stop == "Front").expect("Tab reaches a tile");
    for (offset, stop) in stops[first..first + round.len()].iter().enumerate() {
        assert_eq!(stop, round[offset], "{stops:?}");
    }
    sheet.finish();
}
