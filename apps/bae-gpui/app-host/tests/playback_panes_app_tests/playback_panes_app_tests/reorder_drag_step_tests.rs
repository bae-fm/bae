//! The copy of a dragged entry moves with each step of the pointer.

use bae_gpui_work_budgets::playlist_drag_step;
use gpui::{point, px, Modifiers, MouseButton, TestAppContext};

use super::playlist_interaction_tests::{Stage, ENTRIES, OWN};

#[gpui::test]
async fn playlist_floating_row_follows(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    let start = stage.bounds(ENTRIES[1]).center();
    let took_hold = start + point(px(0.), px(10.));
    stage.drag("Take hold of the second entry", ENTRIES[1], took_hold);
    let top = stage.bounds("track-row-drag").top();
    for step in 1..=10 {
        let moved = px(step as f32);
        stage.window.counted(playlist_drag_step("Move the pointer a pixel"), |window| {
            let at = took_hold + point(px(0.), moved);
            window.visual.simulate_mouse_move(at, MouseButton::Left, Modifiers::none());
        });
        assert_eq!(stage.bounds("track-row-drag").top(), top + moved);
    }
    stage.release("Let the entry go where it was", start, 0);
    assert!(!stage.shows("track-row-drag"));
    stage.finish();
}
