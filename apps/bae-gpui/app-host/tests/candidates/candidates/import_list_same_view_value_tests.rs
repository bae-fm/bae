//! A new value of the view the list already shows: an edit in the selected row's pane writes its
//! draft, and the list's next value has the row as the draft now reads.

use bae_gpui_bae_kit::BridgeImportListItem;
use gpui::TestAppContext;

use super::{
    import_rows::selected_names,
    table_stage::{fixtures, release_row, releases, TableStage},
};

#[gpui::test]
async fn a_new_value_of_the_same_view_keeps_the_selection(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(releases(20))).await;
    table.window.activate_accessibility();
    table.show_selected(vec![release_row(2).candidate_key]);
    let at = table.top_of("Release 2");
    table.click_at(gpui::point(gpui::px(100.), at));
    let focused = table.window.focused_aria();
    assert_eq!(focused["selected"], true, "{focused}");

    let mut rows = releases(20);
    let BridgeImportListItem::Candidate { row, .. } = &mut rows[2] else { unreachable!() };
    row.folder_name = "New title".into();
    table.deliver(rows);

    table.top_of("New title");
    let after = table.window.focused_aria();
    assert_eq!(after["label"], "New title", "{after}");
    assert_eq!(after["selected"], true, "{after}");
    assert_eq!(selected_names(&mut table.window), ["New title"]);
    table.finish();
}
