use bae_gpui_bae_kit::BridgeCoverSelection;
use bae_gpui_work_budgets::cover_save;
use gpui::TestAppContext;

use super::cover_sheet::{file, CoverSheet, RELEASE};

/// Persisted artwork is previewed and saved by library file ID.
#[gpui::test]
async fn persisted_artwork_uses_library_identity(_cx: &mut TestAppContext) {
    let mut sheet = CoverSheet::open(vec![file("library-image-id", false)]).await;
    let file_read = format!("{RELEASE}, ReleaseFile {{ file_id: \"library-image-id\" }}, ");
    assert!(sheet.image_reads().iter().any(|read| read.arguments.starts_with(&file_read)));

    let window = &mut sheet.window;
    sheet.app.counted(cover_save("persisted_artwork_is_saved"), |_| window.shortcut("enter"));

    let selection = BridgeCoverSelection::ReleaseImage { file_id: "library-image-id".into() };
    assert_eq!(*sheet.saved.borrow(), [selection]);
    assert!(!sheet.shows("Change cover"));
    sheet.finish();
}
