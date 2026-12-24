use serde_json::Value;

use super::*;

/// A nine-track side, which splits five and four, in a window of its own whose
/// accessibility is active.
async fn read_stage() -> Stage {
    let mut stage = Stage::open(one_side(9, BridgeTrackRating::Hidden), |_| {}).await;
    stage.window.input.activate_accessibility();
    stage.window.app.settle().unwrap();
    stage
}

fn read(stage: &mut Stage) -> Vec<Value> {
    stage.window.input.read_in_order().into_iter().map(|mut node| node["aria"].take()).collect()
}

/// The names of the rows, in the order a screen reader reads them.
fn rows(read: &[Value]) -> Vec<&str> {
    let items = read.iter().filter(|node| node["role"] == "ListItem");
    items.filter_map(|node| node["label"].as_str()).collect()
}

#[gpui::test]
async fn a_screen_reader_reads_each_column_from_its_first_track(_cx: &mut TestAppContext) {
    let mut stage = read_stage().await;
    let read = read(&mut stage);
    let titles: Vec<_> = (1..=9).map(|number| format!("Track Title {number}")).collect();
    assert_eq!(rows(&read), titles);
    let columns = read.iter().filter(|node| node["role"] == "List").count();
    assert_eq!(columns, 2);
    let row = read.iter().position(|node| node["role"] == "Group").expect("a row is a group");
    let words: Vec<_> = read[row + 1..]
        .iter()
        .filter_map(|node| node["value"].as_str().or_else(|| node["label"].as_str()))
        .take(3)
        .collect();
    assert_eq!(words, ["1", "Track Title 1", "3:00"]);
    stage.finish();
}

#[gpui::test]
async fn a_screen_reader_hears_the_picks_and_the_focused_row(_cx: &mut TestAppContext) {
    let mut stage = read_stage().await;
    stage.pick([1, 3]);
    let read = read(&mut stage);
    let selected: Vec<_> = read
        .iter()
        .filter(|node| node["role"] == "ListItem" && node["selected"] == true)
        .filter_map(|node| node["label"].as_str())
        .collect();
    assert_eq!(selected, ["Track Title 1", "Track Title 3"]);
    let tree = stage.window.input.tree();
    let focused = tree["gpui_focus"].as_str().expect("a row has the keys");
    assert_eq!(tree["nodes"][focused]["aria"]["label"], "Track Title 3", "{tree}");
    stage.finish();
}
