use gpui::{px, TestAppContext};

use super::import_rows::{done_imported_row, ImportRows};

#[gpui::test]
async fn row_renders_from_supplied_upload_presentation(_cx: &mut TestAppContext) {
    let mut rows = ImportRows::open().await;
    let view = rows.row(done_imported_row());
    assert!(rows.app.cx.read(|cx| view.read(cx).height()) > px(0.));
    rows.input.activate_accessibility();
    rows.redraw();
    assert_eq!(rows.names("ListItem"), ["Album Title Sixteen, Artist Name"]);
    rows.finish();
}
