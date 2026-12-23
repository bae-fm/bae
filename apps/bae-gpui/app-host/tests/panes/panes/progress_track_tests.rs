//! The strip before core has said where playback is.

use std::{cell::Cell, rc::Rc, time::Duration};

use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::playback_progress_view_tests::{close, elapsed, filled, open};

#[gpui::test]
async fn playback_strip_starts_empty(_cx: &mut TestAppContext) {
    let mut window = open(Rc::new(Cell::new(0))).await;
    let still = WorkBudget::discrete("An empty strip").allow_draws(0, "there is no line");
    window.counted(still, |input| input.visual.executor().advance_clock(Duration::from_secs(60)));
    assert_eq!(elapsed(&mut window), [""]);
    assert_eq!(filled(&mut window), None);
    close(window);
}
