//! A drag of the window's side edge over a playlist's entries.

use bae_gpui_work_budgets::playlist_resize;
use gpui::{px, size, TestAppContext};

use super::playlist_interaction_tests::{Stage, ENTRIES, OWN};

/// Each size changes only the widths, so it draws once and reads nothing.
#[gpui::test]
async fn resize_reruns_no_body(_cx: &mut TestAppContext) {
    const STEPS: usize = 30;
    let mut stage = Stage::page(OWN).await;
    let opened = stage.window.input.visual.update(|window, _| window.viewport_size());
    let calls = stage.window.app.host.line.calls().len();
    stage.window.counted(playlist_resize(STEPS), |window| {
        for step in 1..=STEPS {
            let width = opened.width - px(5. * step as f32);
            window.resize(size(width, opened.height));
        }
    });
    assert_eq!(stage.window.app.host.line.calls().len(), calls);
    for entry in ENTRIES {
        assert!(stage.shows(entry));
    }
    stage.finish();
}
