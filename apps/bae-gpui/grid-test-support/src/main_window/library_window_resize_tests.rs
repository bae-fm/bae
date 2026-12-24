//! The person drags the window's side edge across a column count, then its bottom edge:
//! each step draws each part of the window once.

use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::{main_window, toggle};
use crate::{grid_fixture::GridFixture, grid_motion_frame::WIDE};

/// The draws of `steps` steps of a drag: one for each step, and one more where the column
/// change's place arrives.
fn drag_budget(interaction: &'static str, steps: usize) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(steps + 2, "GPUI draws each size, and core's answers for the new columns")
}

/// Narrow the window from `width` by `step` points, `steps` times.
fn narrow(fixture: &mut GridFixture, width: f32, step: f32, steps: u16) {
    for index in 1..=steps {
        fixture.resize_to_first_draw(width - step * f32::from(index));
    }
}

/// No step of the drag draws a part of the window twice, or builds one again.
#[gpui::test]
async fn resize_renders_each_part_once_a_draw(_cx: &mut TestAppContext) {
    let mut fixture = main_window(WIDE, 60).await;
    let columns = fixture.rows()[0].len();
    fixture.work();
    narrow(&mut fixture, WIDE.0, 10., 30);
    fixture.answer_before_any_frame();
    drag_budget("Drag the main window's side edge", 30).check(&fixture.work()).unwrap();
    assert_ne!(fixture.rows()[0].len(), columns, "the drag crosses a column count");
    fixture.finish();
}

/// An open card's menu gives the parts no other draws while the window narrows.
#[gpui::test]
async fn resize_under_an_open_menu_renders_each_part_once_a_draw(_cx: &mut TestAppContext) {
    let mut fixture = main_window(WIDE, 60).await;
    toggle(&mut fixture, true);
    fixture.each_motion_frame(|_| {});
    let card = fixture.rows()[0][0];
    fixture.right_click(card);
    fixture.work();
    // Thirty steps of a point stay inside one column count.
    narrow(&mut fixture, WIDE.0, 1., 30);
    drag_budget("Drag the window's edge under a menu", 30).check(&fixture.work()).unwrap();
    fixture.finish();
}
