use std::time::Duration;

use bae_gpui_app_host::import_fixtures::{folder_row, live};
use bae_gpui_bae_kit::{
    BridgeCoverImageSource, BridgeIdentifyingStep, BridgeImageRef, BridgeImportPhase,
    BridgeImportStep, BridgeLibraryImageType, BridgeTriageRow, BridgeTriageStateLine,
};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, MotionSettings};
use bae_gpui_work_budgets::import_step_line;
use gpui::TestAppContext;

use super::import_rows::{line, ImportRows};

const FETCH: &str = "fetch_library_image_bytes";

fn covered(cover: &str) -> BridgeTriageRow {
    BridgeTriageRow {
        cover: Some(BridgeCoverImageSource::Library {
            image: BridgeImageRef {
                id: cover.into(),
                version: "1".into(),
                image_type: BridgeLibraryImageType::Cover,
            },
        }),
        ..folder_row("/library/release")
    }
}

#[gpui::test]
async fn redraw_keeps_the_cover_load(_cx: &mut TestAppContext) {
    let mut rows = ImportRows::open().await;
    rows.app.host.line.hold(FETCH);
    let fetches = |rows: &ImportRows| rows.app.host.line.call_count(FETCH);
    let pending = |rows: &ImportRows| rows.app.host.line.snapshot().pending_calls.len();
    let view = rows.row(covered("cover-1"));
    assert_eq!(fetches(&rows), 1);

    rows.redraw();
    rows.show(&view, covered("cover-1"), true);
    rows.show(&view, covered("cover-1"), false);
    assert_eq!(fetches(&rows), 1, "the redraws left the load alone");

    rows.show(&view, covered("cover-2"), false);
    assert_eq!(fetches(&rows), 2, "another cover starts its own load");
    assert_eq!(pending(&rows), 1, "the first load ended");

    rows.clear();
    assert_eq!(pending(&rows), 0, "a row that leaves ends its load");
    rows.app.host.line.release(FETCH);
    rows.finish();
}

#[gpui::test]
async fn spinner_holds_still_with_its_window(_cx: &mut TestAppContext) {
    let mut rows = ImportRows::open().await;
    let counter = rows.app.cx.update(ViewWorkCounter::install);
    let motion = MotionSettings::default();
    rows.app.cx.update(|cx| {
        // With reduced motion the spinner draws the row again at each step, which this counts.
        cx.set_reduce_motion(true);
        cx.set_global(motion.clone());
        motion.set_fixed(true, cx);
    });
    let mut identifying = folder_row("/library/release");
    identifying.live.identifying = Some(BridgeIdentifyingStep::Running);
    rows.row(identifying);
    let advance = |rows: &ImportRows| {
        rows.app.cx.executor().advance_clock(Duration::from_millis(300));
        rows.app.cx.run_until_parked();
    };
    counter.take();
    advance(&rows);
    assert!(counter.take().is_empty(), "a window that holds spinners still draws nothing");

    rows.app.cx.update(|cx| motion.set_fixed(false, cx));
    rows.app.settle().unwrap();
    counter.take();
    advance(&rows);
    assert!(!counter.take().is_empty(), "the spinner turns");
    rows.finish();
}

#[gpui::test]
async fn a_step_of_one_import_renders_its_line_once_and_no_other_row(_cx: &mut TestAppContext) {
    let mut rows = ImportRows::open().await;
    rows.app.cx.update(|cx| cx.set_reduce_motion(true));
    let importing = |key: &str| {
        let step = BridgeImportStep::Running { phase: BridgeImportPhase::ReadingFiles };
        let mut row = folder_row(key);
        row.live = live(line(BridgeTriageStateLine::Importing { step }));
        row
    };
    rows.row(importing("first"));
    rows.row(importing("other"));
    rows.push_percent(b"first", 20);

    let counter = rows.app.cx.update(ViewWorkCounter::install);
    counter.take();
    rows.push_percent(b"first", 60);
    let work = counter.take();
    import_step_line().check(&work).unwrap();
    let renders: Vec<(&str, usize)> = work
        .values()
        .flat_map(|window| window.renders.iter())
        .map(|(view, instances)| (*view, instances.values().sum()))
        .collect();
    let count = |name: &str| {
        renders.iter().filter(|(view, _)| view.contains(name)).map(|(_, n)| n).sum::<usize>()
    };
    assert_eq!(count("GpuiProgressTrack"), 1, "{renders:?}");
    assert_eq!(count("GpuiImportRow"), 1, "{renders:?}");
    rows.finish();
}
