use bae_gpui_bae_kit::BridgeSortField;
use gpui::{px, TestAppContext};

use crate::bae_app_tests::sort_row;

#[gpui::test]
async fn removable_pill_width(_cx: &mut TestAppContext) {
    let mut window = sort_row("en-US").await;
    window.component.update("Sort by the artist too", |row, _, cx| {
        row.criteria.add(BridgeSortField::Artist);
        cx.notify();
    });
    let pill = window
        .component
        .input
        .visual
        .debug_bounds("sort-pill-artist")
        .expect("the row shows the artist's pill");
    // The board's pill: 12 pt each side round a 53.75 pt field, the 17 pt arrow and the
    // 13.2 pt remove glyph, 6 pt apart.
    let board = px(119.97);
    assert!((pill.size.width - board).abs() < px(1.), "the pill is {} wide", pill.size.width);
    window.close();
}
