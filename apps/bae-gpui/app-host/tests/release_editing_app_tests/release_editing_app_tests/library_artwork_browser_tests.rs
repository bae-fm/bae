use bae_gpui_bae_kit::BridgeCoverImageType;
use bae_gpui_work_budgets::{cover_browse, cover_save};
use gpui::TestAppContext;

use super::cover_sheet::{discogs, file, CoverSheet};

/// The right arrow shows the next picture without looking the covers up again, and Return then
/// saves it.
#[gpui::test]
async fn grid_saves_the_pick(_cx: &mut TestAppContext) {
    let art = discogs("Booklet", BridgeCoverImageType::Booklet);
    let mut sheet = CoverSheet::open(vec![file("front", true), art.clone()]).await;

    sheet.browse(cover_browse("right_arrow_shows_the_next_picture"), "right", art.picture.key);
    assert!(sheet.saved.borrow().is_empty());

    let window = &mut sheet.window;
    sheet.app.counted(cover_save("return_saves_the_picture"), |_| window.shortcut("enter"));

    assert_eq!(Some(&sheet.saved.borrow()[0]), art.picture.selection.as_ref());
    assert!(!sheet.shows("Change cover"));
    assert!(sheet.lookups.borrow().is_empty(), "the lookup ran once");
    sheet.finish();
}
