//! History takes a window that a drag makes shorter with one draw for each size.

use bae_gpui_work_budgets::resize_history;
use gpui::{px, size, TestAppContext};

use super::history_stage::{menu, play, Stage};

#[gpui::test]
async fn history_plays_body(_cx: &mut TestAppContext) {
    const STEPS: usize = 30;
    let plays: Vec<_> = (1..=60).map(|number| play(number, "member-1", 1, number == 1)).collect();
    let mut stage = Stage::open(|history| history.give(None, plays, menu(None))).await;
    let reported = stage.window.calls("history_list_view.set_visible").len();
    stage.window.app.take_work();

    for step in 1..=STEPS {
        stage.window.input.resize(size(px(800.), px(600. - 5. * step as f32)));
        stage.window.app.settle().unwrap();
    }

    // The list asks for its rows again only when the rows in view change, and each of those
    // answers draws once.
    let changes = stage.window.calls("history_list_view.set_visible").len() - reported;
    resize_history(STEPS + changes)
        .check(&stage.window.app.take_work())
        .unwrap_or_else(|error| panic!("{error}"));
    stage.finish();
}
