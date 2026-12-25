use bae_gpui_bae_kit::BridgeCoverImageType;
use bae_gpui_work_budgets::cover_lightbox_open;
use gpui::TestAppContext;
use serde_json::Value;

use super::cover_sheet::{discogs, CoverSheet};

/// Add the label of each node under `node` of `tree` that has one to `labels`, in order.
fn labels_within(tree: &Value, node: &Value, labels: &mut Vec<String>) {
    for child in node["children"].as_array().into_iter().flatten() {
        let child = &tree["nodes"][child.as_str().expect("a child has an id")];
        labels.extend(child["aria"]["label"].as_str().map(str::to_owned));
        labels_within(tree, child, labels);
    }
}

/// Tab stops only at named buttons.
#[gpui::test]
async fn closed_tab_stops_are_named(_cx: &mut TestAppContext) {
    let front = discogs("Front", BridgeCoverImageType::Front);
    let back = discogs("Back", BridgeCoverImageType::Back);
    let mut sheet = CoverSheet::open(vec![front, back]).await;
    sheet.opened.window.activate_accessibility();
    sheet.app.settle().expect("the tree draws");

    let mut stops = Vec::new();
    for _ in 0..12 {
        sheet.opened.window.shortcut("tab");
        sheet.app.settle().expect("the focus moves");
        let node = sheet.opened.window.focused_aria();
        let role = node["role"].as_str().expect("a focused node has a role");
        let label = node["label"].as_str().unwrap_or_default().to_owned();
        assert!(role.ends_with("Button") && !label.is_empty(), "{role} {label}: {node}");
        stops.push(label);
    }

    // The tiles, the preview's picture, the steps, Use as cover and Done, round and round.
    let round = [
        "Front",
        "Back",
        "View in lightbox",
        "Previous image",
        "Next image",
        "Use as cover",
        "Done",
    ];
    let first = stops.iter().position(|stop| stop == "Front").expect("Tab reaches a tile");
    for (offset, stop) in stops[first..first + round.len()].iter().enumerate() {
        assert_eq!(stop, round[offset], "{stops:?}");
    }
    sheet.finish();
}

/// With the lightbox open, it is modal to a screen reader and has none of the gallery's
/// controls, and Tab goes round the lightbox's own controls.
#[gpui::test]
async fn lightbox_takes_the_keyboard(_cx: &mut TestAppContext) {
    let front = discogs("Front", BridgeCoverImageType::Front);
    let back = discogs("Back", BridgeCoverImageType::Back);
    let mut sheet = CoverSheet::open(vec![front, back]).await;
    let gallery = ["Use as cover", "Done", "View in lightbox", "Previous image", "Next image"];
    sheet.opened.window.activate_accessibility();
    sheet.app.settle().expect("the tree draws");
    sheet.press(cover_lightbox_open("open_with_space", 3), "space");

    assert_eq!(sheet.lightbox_shows().as_deref(), Some("Front"));
    let dialog = sheet.opened.window.accessible_node("Dialog", "Front");
    assert_eq!(dialog["aria"]["modal"], true, "{dialog}");
    let mut read = Vec::new();
    labels_within(&sheet.opened.window.tree(), &dialog, &mut read);
    assert!(read.iter().any(|label| label == "Close"), "{read:?}");
    assert!(!read.iter().any(|label| gallery.contains(&label.as_str())), "{read:?}");
    for _ in 0..16 {
        sheet.opened.window.shortcut("tab");
        sheet.app.settle().expect("the focus moves");
        let node = sheet.opened.window.focused_aria();
        let label = node["label"].as_str().unwrap_or_default();
        assert!(!label.is_empty() && !gallery.contains(&label), "{node}");
    }
    sheet.finish();
}
