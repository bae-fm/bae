//! The buttons for the work that runs, and their popovers.

use bae_gpui_import_window::{ImportListControls, ImportListControlsState};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::stage::{controls, counts, scanning, Stage};

fn running(identified: u32, admitted: u32, imports: u32) -> ImportListControlsState {
    ImportListControlsState {
        counts: Some(counts(identified, admitted, imports)),
        ..Default::default()
    }
}

fn show(
    stage: &mut Stage<ImportListControls>,
    label: &'static str,
    state: ImportListControlsState,
) {
    stage.change(label, |controls, window, cx| controls.show(state, window, cx));
}

/// Whether a button named `label` is drawn.
fn has(stage: &mut Stage<ImportListControls>, id: &'static str) -> bool {
    stage.layers.component.input.visual.debug_bounds(id).is_some()
}

#[gpui::test]
async fn a_button_shows_only_while_its_work_runs(_cx: &mut TestAppContext) {
    let mut stage = controls(running(0, 0, 0)).await;
    for id in ["import-identifying", "import-importing", "import-scanning"] {
        assert!(!has(&mut stage, id), "{id}");
    }
    let all = ImportListControlsState { scanning: true, ..running(1, 3, 2) };
    show(&mut stage, "work starts", all);
    for id in ["import-identifying", "import-importing", "import-scanning"] {
        assert!(has(&mut stage, id), "{id}");
    }
    stage.close();
}

#[gpui::test]
async fn cancel_on_running_imports_sends_one_call(_cx: &mut TestAppContext) {
    let mut stage = controls(running(0, 0, 2)).await;
    stage.press(WorkBudget::discrete("open the imports' popover"), "import-importing");
    assert_eq!(stage.words(), ["Importing…", "2", "Cancel all"]);

    stage.press(WorkBudget::discrete("cancel every import"), "import-cancel-all");

    assert_eq!(stage.log(), ["cancel imports"]);
    assert!(stage.words().is_empty(), "{:?}", stage.words());
    stage.close();
}

#[gpui::test]
async fn the_identifying_popover_goes_to_a_row_and_cancels(_cx: &mut TestAppContext) {
    let mut stage = controls(running(4, 10, 0)).await;
    stage.press(WorkBudget::discrete("open the identifying popover"), "import-identifying");
    assert_eq!(stage.words(), ["Identifying", "4 of 10", "Cancel all"]);

    stage.press(WorkBudget::discrete("go to a row being identified"), "import-go-to-unidentified");
    assert_eq!(stage.log(), ["go to unidentified"]);

    show(&mut stage, "one more is identified", running(5, 10, 0));
    assert_eq!(stage.words(), ["Identifying", "5 of 10", "Cancel all"]);

    stage.press(WorkBudget::discrete("cancel every lookup"), "import-cancel-all");
    assert_eq!(stage.log(), ["go to unidentified", "cancel identification"]);
    assert!(stage.words().is_empty(), "{:?}", stage.words());
    stage.close();
}

#[gpui::test]
async fn the_scan_popover_lists_each_folder_with_its_count(_cx: &mut TestAppContext) {
    let folders = |found| ImportListControlsState {
        scanning: true,
        scanning_folders: vec![scanning("Music", found)],
        ..Default::default()
    };
    let mut stage = controls(folders(3)).await;
    stage.press(WorkBudget::discrete("open the scan's popover"), "import-scanning");
    assert_eq!(stage.words(), ["Music", "3 found"]);

    show(&mut stage, "a scan stores a folder", folders(4));
    assert_eq!(stage.words(), ["Music", "4 found"]);
    stage.close();
}

#[gpui::test]
async fn a_popover_closes_as_its_work_ends(_cx: &mut TestAppContext) {
    let mut stage = controls(running(0, 0, 1)).await;
    stage.press(WorkBudget::discrete("open the imports' popover"), "import-importing");

    show(&mut stage, "the import ends", running(0, 0, 0));

    assert!(stage.words().is_empty(), "{:?}", stage.words());
    assert!(!has(&mut stage, "popover"));
    stage.close();
}

#[gpui::test]
async fn the_buttons_are_named_and_reached_in_order(_cx: &mut TestAppContext) {
    let all = ImportListControlsState {
        scanning: true,
        menu: Some(super::stage::menu_state(super::stage::entries(0), super::stage::complete())),
        ..running(1, 3, 2)
    };
    let mut stage = controls(all).await;
    let names =
        ["Identifying", "Importing…", "Scanning folders", "Sorting, filtering and watched folders"];
    for name in names {
        stage.node("Button", name);
    }
    for name in names {
        stage.keys("tab");
        assert_eq!(stage.focused(), name);
    }
    stage.close();
}
