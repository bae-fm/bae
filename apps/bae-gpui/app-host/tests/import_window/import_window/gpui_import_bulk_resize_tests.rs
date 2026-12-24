//! The person drags the window's edge while a selection of several folders shows its card.

use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, size, TestAppContext};

use super::Bulk;

#[gpui::test]
fn resize_builds_no_card(cx: &mut TestAppContext) {
    let mut bulk = Bulk::open(cx, 700.);
    let before = bulk.window.visual.debug_bounds("bulk-card").expect("the card is drawn");
    // A cached view draws again when it moves, so each size draws the centered card once, and
    // no more often.
    bulk.counted(cx, WorkBudget::discrete("Resize the window"), |bulk, _| {
        bulk.window.resize(size(px(700.), px(640.)));
    });
    let after = bulk.window.visual.debug_bounds("bulk-card").expect("the card is drawn");
    assert_eq!(after.size, before.size);
    assert!(after.origin.x < before.origin.x, "{after:?} stays in the pane's middle");
    bulk.close(cx);
}
