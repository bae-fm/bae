//! What Find online keeps on screen while core sends the folder again.

use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::{gpui_import_folder_tests::searching, import_folder_stage::FIRST};
use crate::import_fixtures::candidate_summary;

#[gpui::test]
async fn automatic_identification_keeps_the_open_results_visible(_cx: &mut TestAppContext) {
    let mut stage = searching().await;
    let row = "pressing:MusicBrainz:hr-1042-mb";
    let before = stage.window.input.visual.debug_bounds(row).expect("the results show");
    let calls = stage.window.app.host.line.calls().len();

    let changed = candidate_summary("New title", "1987");
    stage.window.app.counted(WorkBudget::discrete("Core sends the draft again"), |_| {
        stage.candidates.summary.answer(FIRST.to_vec(), Some(changed));
    });

    // The pane stays on the results, and moves nowhere.
    assert_eq!(stage.window.input.visual.debug_bounds(row), Some(before));
    // The read that answered asks for its next value, and the pane asks for nothing else.
    let made: Vec<_> = stage
        .window
        .app
        .host
        .line
        .calls()
        .split_off(calls)
        .into_iter()
        .map(|call| call.name)
        .collect();
    assert_eq!(made, ["subscribe_import_candidate_summary.next"]);
    stage.finish();
}
