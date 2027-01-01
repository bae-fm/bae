//! The pane a selection of several folders is acted on through.

use std::time::Duration;

use bae_gpui_bae_kit::{
    BridgeCandidateAction, BridgeImportDestination, BridgeImportFastValue,
    BridgeImportFastValueChange, BridgeRecordedStorage, BridgeSelectionActionProgress,
    BridgeStorageLocation,
};
use bae_gpui_work_budgets::{WorkBudget, GLIDE_AT_120_HZ_DRAWS, GLIDE_AT_60_HZ_DRAWS};
use gpui::{px, Modifiers, TestAppContext};

use super::{synced, Bulk};

/// Where imported files go is asked for a library that is kept elsewhere, by one pop-up on the
/// *Import* row, which adds no row. The computer that keeps the library has one place for them.
#[gpui::test]
fn the_destination_follows_where_the_library_is_kept(cx: &mut TestAppContext) {
    let mut bulk = Bulk::open(cx, 700.);
    assert!(bulk.window.visual.debug_bounds("bulk-import-destination").is_none());
    let alone = bulk.window.visual.debug_bounds("bulk-card").expect("the card is drawn");
    bulk.counted(cx, WorkBudget::discrete("The library starts to sync"), |bulk, cx| {
        cx.update(|cx| bulk.config.apply_recorded_storage_snapshot(synced(), cx));
    });
    assert!(bulk.window.visual.debug_bounds("bulk-import-destination").is_some());
    let grown = bulk.window.visual.debug_bounds("bulk-card").unwrap().size.height;
    let growth = grown - alone.size.height;
    assert!(growth >= px(0.) && growth < px(12.), "the pop-up adds no row: {growth:?}");

    bulk.counted(
        cx,
        WorkBudget::discrete("This computer starts to keep the library"),
        |bulk, cx| {
            let location = Some(BridgeStorageLocation::OwnComputer { computer: None });
            let kept_here = BridgeRecordedStorage { location, access: None };
            cx.update(|cx| bulk.config.apply_recorded_storage_snapshot(kept_here, cx));
        },
    );
    assert!(bulk.window.visual.debug_bounds("bulk-import-destination").is_none());
    bulk.close(cx);
}

#[gpui::test]
fn a_press_on_the_destinations_menu_sends_no_import(cx: &mut TestAppContext) {
    let mut bulk = Bulk::open(cx, 700.);
    cx.update(|cx| bulk.config.apply_recorded_storage_snapshot(synced(), cx));
    bulk.settle(cx);
    bulk.counted(
        cx,
        WorkBudget::discrete("Open the destination's menu")
            .allow_draws(3, "GPUI draws the press, the release and the menu"),
        |bulk, _| bulk.window.click("bulk-import-destination"),
    );
    // The button shows the cloud, so only the menu says this computer.
    let this_computer = bulk
        .window
        .painted_texts()
        .into_iter()
        .find(|(words, _)| words == "This computer")
        .expect("the menu offers this computer")
        .1;
    bulk.counted(
        cx,
        WorkBudget::discrete("Choose this computer")
            .allow_draws(3, "GPUI draws the press, the release and the menu closing"),
        |bulk, _| bulk.window.visual.simulate_click(this_computer.center(), Modifiers::none()),
    );
    assert_eq!(*bulk.chosen.borrow(), [BridgeImportDestination::ThisDevice]);
    assert!(bulk.performed.borrow().is_empty());
    bulk.close(cx);
}

/// Of the preferences the card shows the destination alone, so a change of another draws none.
#[gpui::test]
fn another_preference_renders_no_card(cx: &mut TestAppContext) {
    let bulk = Bulk::open(cx, 700.);
    let mut config = bulk.config.config().read_with(cx, |config, _| config.clone());
    config.show_remaining_time = !config.show_remaining_time;
    bulk.counter.take();
    cx.update(|cx| bulk.config.apply_config_snapshot(config, cx));
    bulk.settle(cx);
    let work = bulk.counter.take();
    let views: Vec<&str> =
        work.values().flat_map(|window| window.renders.keys().copied()).collect();
    assert!(views.is_empty(), "{views:?}");
    bulk.close(cx);
}

#[gpui::test]
fn a_press_on_a_row_passes_its_offer(cx: &mut TestAppContext) {
    let mut bulk = Bulk::open(cx, 700.);
    bulk.counted(cx, WorkBudget::discrete("Press Skip selected"), |bulk, _| {
        bulk.window.click("bulk-skip");
    });
    assert_eq!(*bulk.performed.borrow(), [BridgeCandidateAction::Skip]);
    // *Combine as one release* fits no folder, so it takes no press.
    bulk.counted(cx, WorkBudget::discrete("Press a row that fits none"), |bulk, _| {
        bulk.window.click("bulk-combine");
    });
    assert_eq!(*bulk.performed.borrow(), [BridgeCandidateAction::Skip]);
    bulk.close(cx);
}

#[gpui::test]
fn a_running_action_takes_no_press_and_cancels(cx: &mut TestAppContext) {
    let mut bulk = Bulk::open_with(cx, 700., Bulk::skipping());
    cx.update(|cx| bulk.config.apply_recorded_storage_snapshot(synced(), cx));
    bulk.settle(cx);
    bulk.start_action(cx);
    bulk.window.click("bulk-skip");
    bulk.window.click("bulk-import-destination");
    // Tab reaches *Import*, then its destination.
    for _ in 0..2 {
        bulk.window.shortcut("tab");
        bulk.window.press_space();
    }
    bulk.settle(cx);
    assert!(bulk.performed.borrow().is_empty(), "neither the pointer nor the keys press a row");
    let words = bulk.window.painted_words();
    assert!(!words.contains(&"This computer".to_string()), "no menu opens: {words:?}");
    bulk.counted(
        cx,
        WorkBudget::discrete("Cancel the running action")
            .allow_draws(3, "GPUI draws the press, the release and the pane without its progress"),
        |bulk, _| bulk.window.click("bulk-cancel"),
    );
    // Core has not answered the action, so *Cancel* alone ended it.
    assert!(!bulk.selection.read_with(cx, |selection, _| selection.is_running()));
    assert!(bulk.window.visual.debug_bounds("bulk-cancel").is_none());
    assert!(
        bulk.line.call_count("selection_action_progress.cancel") > 0,
        "{:?}",
        bulk.line.calls()
    );
    bulk.finish_action(cx);
    bulk.close(cx);
}

fn progress(completed: u64) -> Vec<BridgeImportFastValueChange> {
    vec![BridgeImportFastValueChange {
        key: Vec::new(),
        value: Some(BridgeImportFastValue::SelectionActionProgress {
            progress: BridgeSelectionActionProgress {
                completed,
                total: 4,
                fraction: Some(completed as f64 / 4.),
            },
        }),
    }]
}

/// The first value shows at once, and a pushed step glides the bar's leaf from the value on the
/// screen over 250 ms.
fn check_glide(cx: &mut TestAppContext, frame: Duration, draws: usize) {
    let mut bulk = Bulk::open_with(cx, 700., Bulk::skipping());
    bulk.start_action(cx);
    cx.update(|cx| cx.set_reduce_motion(false));
    assert!(bulk.window.painted_words().contains(&"Skip selected".to_string()));
    let source = bulk.fake.progress().expect("the action follows its progress");
    bulk.counter.take();
    source.owe(Ok(progress(1)));
    assert!(bulk.line.hand_on_next());
    cx.run_until_parked();
    WorkBudget::discrete("Show the first count")
        .allow_draws(1, "The first value shows at once")
        .check(&bulk.counter.take())
        .unwrap();
    assert!(bulk.window.painted_words().contains(&"Skip selected (4)".to_string()));

    bulk.counter.take();
    source.owe(Ok(progress(3)));
    assert!(bulk.line.hand_on_next());
    cx.run_until_parked();
    bulk.step_frames(cx, frame, draws + 2);
    let work = bulk.counter.take();
    WorkBudget::discrete("Glide the bar to the next count")
        .allow_draws(draws, "A quarter-second glide includes its endpoints")
        .check(&work)
        .unwrap();
    // The step draws the bar, and the views around it as GPUI does, and builds no other view.
    let views: std::collections::BTreeSet<&str> =
        work.values().flat_map(|window| window.renders.keys().copied()).collect();
    assert!(views.iter().any(|view| view.ends_with("GpuiProgressTrack")), "{views:?}");
    assert!(!views.iter().any(|view| view.ends_with("GpuiImportBulkCard")), "{views:?}");

    bulk.finish_action(cx);
    bulk.close(cx);
}

#[gpui::test]
fn a_step_of_the_progress_renders_its_leaf_alone(cx: &mut TestAppContext) {
    check_glide(cx, Duration::from_nanos(16_666_667), GLIDE_AT_60_HZ_DRAWS);
}

#[gpui::test]
fn a_step_of_the_progress_glides_at_120_hz(cx: &mut TestAppContext) {
    check_glide(cx, Duration::from_nanos(8_333_334), GLIDE_AT_120_HZ_DRAWS);
}

/// A screen reader hears each row as its name and count in one phrase, in the order shown, and
/// Tab goes through them.
#[gpui::test]
fn the_rows_have_names_in_order_and_take_focus(cx: &mut TestAppContext) {
    let mut bulk = Bulk::open(cx, 700.);
    cx.update(|cx| bulk.config.apply_recorded_storage_snapshot(synced(), cx));
    bulk.settle(cx);
    bulk.window.activate_accessibility();
    bulk.settle(cx);
    let controls: Vec<String> = bulk
        .window
        .read_in_order()
        .iter()
        .filter(|node| matches!(node["aria"]["role"].as_str(), Some("Button" | "ComboBox")))
        .map(|node| node["aria"]["label"].as_str().expect("a control has a name").to_string())
        .collect();
    assert_eq!(
        controls,
        ["Import Cloud 1", "Import to", "Combine as one release 0", "Skip selected 2"]
    );
    // *Import*, its destination, then *Skip selected*; a row that fits no folder takes no focus.
    for _ in 0..3 {
        bulk.window.shortcut("tab");
        bulk.settle(cx);
    }
    bulk.window.press_space();
    bulk.settle(cx);
    assert_eq!(*bulk.performed.borrow(), [BridgeCandidateAction::Skip]);
    bulk.close(cx);
}
