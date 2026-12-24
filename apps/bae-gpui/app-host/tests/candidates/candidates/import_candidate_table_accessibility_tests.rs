//! What a screen reader and the keyboard find in the import list's table: each row and header by
//! its name, and each header once, pinned or not.

use gpui::{point, px, TestAppContext};

use bae_gpui_import_window::ImportCandidateTableLayout;
use bae_gpui_work_budgets::import_list_press;

use super::table_stage::{fixtures, grouped, TableStage};

#[gpui::test]
async fn a_screen_reader_hears_each_header_once(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(grouped(80, &[0, 20]))).await;
    let resting = table.painted_at("Group 0")[0];
    table.window.activate_accessibility();
    table.app.settle().unwrap();

    // The header is on top: the screen reader hears its row, and not the header pinned over it.
    assert_eq!(table.names("Button"), ["Group 0"]);
    assert_eq!(table.names("List"), [""]);
    assert_eq!(table.names("ListItem")[..2], ["Release 1", "Release 2"]);
    table.scroll(px(4.));
    assert_eq!(table.names("Button"), ["Group 0"]);

    // Its row has left the view: the pinned header is the one heard, and Tab reaches it.
    table.scroll(ImportCandidateTableLayout::row_height() * 3.);
    assert_eq!(table.names("Button"), ["Group 0"]);
    let row = table.top_of("Release 5");
    table.click_at(point(px(100.), row));
    table.window.shortcut("shift-tab");
    table.app.settle().unwrap();
    assert_eq!(table.window.focused_aria()["label"], "Group 0");

    // A press on the pinned header folds its group.
    table.counted(import_list_press("Fold a group"), |table| {
        table.click_at(point(px(100.), resting + px(2.)));
    });
    assert_eq!(table.asked(), ["expand Group 0 false"]);
    table.finish();
}

#[gpui::test]
async fn a_press_on_the_header_pinned_over_its_row_folds_its_group(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(grouped(80, &[0, 20]))).await;
    let resting = table.painted_at("Group 0")[0];
    table.scroll(px(4.));

    table.counted(import_list_press("Fold a group"), |table| {
        table.click_at(point(px(100.), resting + px(2.)));
    });

    assert_eq!(table.asked(), ["expand Group 0 false"]);
    table.finish();
}
