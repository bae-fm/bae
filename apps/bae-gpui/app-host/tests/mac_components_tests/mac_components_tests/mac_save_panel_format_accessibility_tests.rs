//! The Save as sheet's format line, read as a screen reader reads it.

use gpui::TestAppContext;

use super::save_stage::{flac, mp3, Saving};

#[gpui::test]
async fn pop_up_is_named_by_its_label(_cx: &mut TestAppContext) {
    let mut saving = Saving::open(vec![flac("a", "FLAC"), mp3("b", "MP3")], "a", |_| {}).await;
    saving.start("track-4");
    saving.stage.input.activate_accessibility();
    saving.stage.app.settle().unwrap();

    let tree = saving.stage.input.tree();
    let nodes = tree["nodes"].as_object().unwrap();
    let pop_ups: Vec<_> =
        nodes.values().filter(|node| node["aria"]["role"] == "ComboBox").collect();
    assert_eq!(pop_ups.len(), 1, "{tree}");
    assert_eq!(pop_ups[0]["aria"]["label"], "Format", "{tree}");
    assert_eq!(pop_ups[0]["aria"]["value"], "FLAC", "{tree}");
    saving.finish();
}
