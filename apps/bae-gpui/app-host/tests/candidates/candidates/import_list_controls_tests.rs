//! The buttons for the work that runs, and their popovers.

use bae_gpui_app_host::screen_reader::screen_reader_opens_and_closes;
use bae_gpui_bae_kit::BridgeFolderScans;
use bae_gpui_import_window::{ImportListControls, ImportListControlsState};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{Pixels, TestAppContext};

use super::stage::{
    complete, controls, controls_counting, counts, entries, folder_scans, menu_state, scanning,
    Stage,
};

fn running(identified: u32, admitted: u32, imports: u32) -> ImportListControlsState {
    ImportListControlsState {
        counts: Some(counts(identified, admitted, imports)),
        ..Default::default()
    }
}

/// The scans as they stand while bae scans a folder.
fn scan_running() -> Option<BridgeFolderScans> {
    Some(BridgeFolderScans { scanning: true, ..folder_scans(Vec::new()) })
}

fn show(
    stage: &mut Stage<ImportListControls>,
    label: &'static str,
    state: ImportListControlsState,
) {
    stage.change(label, |controls, window, cx| controls.show(state, window, cx));
}

/// The width of the box `words` are painted in.
fn width_of(stage: &mut Stage<ImportListControls>, words: &str) -> Pixels {
    let painted = stage.layers.component.input.painted_texts();
    let named = painted.iter().find(|(shown, _)| shown == words);
    named.unwrap_or_else(|| panic!("{words} is not painted: {painted:?}")).1.size.width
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
    let all = ImportListControlsState { folder_scans: scan_running(), ..running(1, 3, 2) };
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

/// The count the popover's *Identifying* button reads as its value. The button that opened the
/// popover has the same name, and no description.
fn identified(stage: &mut Stage<ImportListControls>) -> serde_json::Value {
    let read = stage.layers.component.input.read_aria().into_iter();
    let mut described =
        read.filter(|node| node["description"] == "Go to a candidate still being identified");
    described.next().expect("the popover has the button")["value"].take()
}

#[gpui::test]
async fn the_identifying_popover_goes_to_a_row_and_cancels(_cx: &mut TestAppContext) {
    let mut stage = controls(running(4, 10, 0)).await;
    stage.press(WorkBudget::discrete("open the identifying popover"), "import-identifying");
    assert_eq!(stage.words(), ["Identifying", "4 of 10", "Cancel all"]);
    stage.node("Button", "Cancel all");
    assert_eq!(identified(&mut stage), "4 of 10");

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
async fn the_identifying_popover_keeps_its_counts_width_as_it_gains_a_digit(
    _cx: &mut TestAppContext,
) {
    let mut stage = controls(running(9, 130, 0)).await;
    stage.press(WorkBudget::discrete("open the identifying popover"), "import-identifying");
    let one_digit = width_of(&mut stage, "9 of 130");

    show(&mut stage, "a tenth is identified", running(10, 130, 0));
    assert_eq!(width_of(&mut stage, "10 of 130"), one_digit);

    show(&mut stage, "a hundredth is identified", running(100, 130, 0));
    assert_eq!(width_of(&mut stage, "100 of 130"), one_digit);
    stage.close();
}

/// Bae scanning the watched folder Music.
fn scanning_music() -> ImportListControlsState {
    ImportListControlsState {
        folder_scans: scan_running(),
        scanning_folders: vec![scanning("Music")],
        ..Default::default()
    }
}

#[gpui::test]
async fn the_scan_popover_lists_each_folder_with_its_count(_cx: &mut TestAppContext) {
    let (mut stage, counts) = controls_counting(scanning_music()).await;
    stage.press(WorkBudget::discrete("open the scan's popover"), "import-scanning");
    // A folder the scan has not listed shows its name alone.
    assert_eq!(stage.words(), ["Music"]);

    counts.publish(&mut stage, "Music", 3, 12);
    assert_eq!(stage.words(), ["Music", "3 of 12 folders"]);

    counts.publish(&mut stage, "Music", 4, 12);
    assert_eq!(stage.words(), ["Music", "4 of 12 folders"]);
    // Dropping the feed ends the read it holds open.
    drop(counts);
    stage.close();
}

#[gpui::test]
async fn the_scan_popover_keeps_its_counts_width_as_folders_are_read(_cx: &mut TestAppContext) {
    let (mut stage, counts) = controls_counting(scanning_music()).await;
    stage.press(WorkBudget::discrete("open the scan's popover"), "import-scanning");
    counts.publish(&mut stage, "Music", 9, 1_000);
    let one_digit = width_of(&mut stage, "9 of 1,000 folders");

    counts.publish(&mut stage, "Music", 100, 1_000);
    assert_eq!(width_of(&mut stage, "100 of 1,000 folders"), one_digit);
    // Dropping the feed ends the read it holds open.
    drop(counts);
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
        folder_scans: scan_running(),
        menu: menu_state(entries(0), complete()).menu,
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

/// Whether assistive technology reads the list menu's button, named `name`, as open.
fn expanded(stage: &mut Stage<ImportListControls>, name: &str) -> bool {
    stage.node("Button", name)["aria"]["expanded"]
        .as_bool()
        .expect("a menu button says if it is open")
}

#[gpui::test]
async fn tab_reaches_the_list_menu_button_and_space_opens_it(_cx: &mut TestAppContext) {
    let menu = "Sorting, filtering and watched folders";
    let state = ImportListControlsState {
        counts: Some(counts(0, 0, 1)),
        ..menu_state(entries(0), complete())
    };
    let mut stage = controls(state).await;
    assert!(!expanded(&mut stage, menu));
    stage.keys("tab");
    assert_eq!(stage.focused(), "Importing…");

    stage.keys_within(WorkBudget::discrete("Tab to the list menu's button"), "tab");
    assert_eq!(stage.focused(), menu);

    stage
        .layers
        .component
        .counted(WorkBudget::discrete("Space opens the list menu"), |window| window.press_space());
    assert!(expanded(&mut stage, menu));
    assert!(stage.words().contains(&"Newest first".to_owned()), "{:?}", stage.words());

    stage.keys_within(WorkBudget::discrete("Escape closes the list menu"), "escape");
    assert!(!expanded(&mut stage, menu));
    assert!(stage.words().is_empty(), "{:?}", stage.words());
    assert_eq!(stage.focused(), menu);
    // Opening and closing the menu chose none of its lines.
    assert!(stage.log().is_empty(), "{:?}", stage.log());
    stage.close();
}

#[gpui::test]
async fn a_screen_reader_opens_and_closes_the_list_menu(_cx: &mut TestAppContext) {
    let mut stage = controls(menu_state(entries(0), complete())).await;
    let component = &mut stage.layers.component;

    screen_reader_opens_and_closes(&mut component.app, &mut component.input, "import-list-menu");
    stage.close();
}

#[gpui::test]
async fn a_screen_reader_opens_and_closes_a_work_popover(_cx: &mut TestAppContext) {
    let mut stage = controls(running(0, 0, 2)).await;
    let component = &mut stage.layers.component;

    screen_reader_opens_and_closes(&mut component.app, &mut component.input, "import-importing");
    stage.close();
}
