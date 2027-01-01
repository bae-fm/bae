//! The Storage sheet follows its two reads, sorts its files and closes.

use std::any::type_name;

use bae_gpui_album_page::{GpuiReleaseFileTable, GpuiStorageBand};
use bae_gpui_bae_kit::{
    BridgeError, BridgeErrorCategory, BridgeOriginalProblem, BridgeReleaseFileColumn,
    BridgeReleaseStorageAction, BridgeReleaseStorageBand, BridgeReleaseStorageState,
    BridgeUnavailableOriginals, LibraryHome,
};
use bae_gpui_bae_kit_services::KeyedDetailDelivery;
use bae_gpui_fake_core::FakeReleaseEditor;
use bae_gpui_services::file_manager::FileManagerError;
use bae_gpui_storage_cells::GpuiStorageChip;
use bae_gpui_work_budgets::{storage_sheet_answer, WorkBudget};
use gpui::{point, TestAppContext};

use super::storage_sheet_stage::{band, file, request, uploading, Sheet, RELEASE};
use crate::storage_fixtures::first_files_request;

const SORT: &str = "subscribe_release_files.set_request";

fn resting() -> BridgeReleaseStorageBand {
    band(BridgeReleaseStorageState::OnOneDevice, &[BridgeReleaseStorageAction::Upload])
}

#[gpui::test]
async fn the_sheet_follows_its_bands_read(_cx: &mut TestAppContext) {
    let mut sheet = Sheet::open(resting()).await;
    assert!(!sheet.words().iter().any(|word| word == "Uploading"));
    sheet.answer_band(Some(uploading()));
    let words = sheet.words();
    assert!(words.iter().any(|word| word == "Uploading"), "{words:?}");
    assert!(!sheet.shows("storage-move-to-cloud"));
    assert!(!sheet.shows("storage-export"));
    sheet.finish();
}

#[gpui::test]
async fn a_new_window_scale_measures_the_band_again(_cx: &mut TestAppContext) {
    let mut sheet = Sheet::open(uploading()).await;
    sheet.actions.stage.input.scale(1.25);
    sheet.actions.stage.app.settle().unwrap();
    let files = |sheet: &mut Sheet| {
        let heading = sheet.actions.stage.input.visual.debug_bounds("release-files-name");
        heading.expect("the files' table is drawn").origin.y
    };
    let scaled = files(&mut sheet);

    // The actions hide while the upload runs, so this answer's band is as tall, measured again.
    let storage_actions = vec![BridgeReleaseStorageAction::Upload];
    sheet.answer_band(Some(BridgeReleaseStorageBand { storage_actions, ..uploading() }));

    assert_eq!(scaled, files(&mut sheet));
    sheet.finish();
}

#[gpui::test]
async fn a_release_that_left_the_library_says_so(_cx: &mut TestAppContext) {
    let mut sheet = Sheet::open(resting()).await;
    sheet.answer_band(None);
    let words = sheet.words();
    let line = "This release is no longer in the library.";
    assert!(words.iter().any(|word| word == line), "{words:?}");
    assert!(!sheet.shows("storage-state"));
    sheet.finish();
}

#[gpui::test]
async fn the_chips_progress_renders_the_chip_and_not_the_table(_cx: &mut TestAppContext) {
    let mut sheet = Sheet::open_with(uploading(), vec![file("a.log")], |_| {}).await;
    let work = sheet.upload_progress(0.5);
    for window in work.values() {
        let table = window.renders.get(std::any::type_name::<GpuiReleaseFileTable>());
        assert_eq!(table, None, "the table rendered: {:?}", window.renders);
        let chip = window.renders.get(std::any::type_name::<GpuiStorageChip>());
        assert!(chip.is_some(), "the chip renders its new fill: {:?}", window.renders);
    }
    sheet.finish();
}

#[gpui::test]
async fn a_files_answer_renders_no_part_of_the_band(_cx: &mut TestAppContext) {
    let mut sheet = Sheet::open_with(uploading(), vec![file("a.log")], |_| {}).await;
    let storage = sheet.storage.clone();
    let budget = storage_sheet_answer("Answer the files' read");
    let work = sheet.actions.stage.app.counted(budget, |_| {
        let files = vec![file("a.log"), file("b.log")];
        storage.release_files_read().owe(Ok(KeyedDetailDelivery {
            id: Some(first_files_request(RELEASE)),
            value: Some(files),
        }));
    });
    assert!(sheet.shows("release-file-b.log"));
    for window in work.values() {
        for view in [type_name::<GpuiStorageBand>(), type_name::<GpuiStorageChip>()] {
            assert_eq!(window.renders.get(view), None, "{view} rendered: {:?}", window.renders);
        }
    }
    sheet.finish();
}

#[gpui::test]
async fn a_new_sort_sends_one_request_and_keeps_the_rows(_cx: &mut TestAppContext) {
    let band = resting();
    let mut sheet = Sheet::open_with(band, vec![file("a.log"), file("b.log")], |_| {}).await;
    let storage = sheet.storage.clone();
    let line = sheet.actions.stage.app.host.line.clone();
    let budget = WorkBudget::discrete("Sort the files by size")
        .allow_draws(3, "GPUI draws the press, the release and the sorted files");
    sheet.actions.stage.counted(budget, |window| {
        window.click("release-files-size");
        window.visual.run_until_parked();
        let asked = line.calls_of(SORT);
        assert_eq!(asked.len(), 2, "one request for the first sort, one for the new: {asked:?}");
        let row = |window: &mut bae_gpui_app_test_support::HarnessWindow, id| {
            window.visual.debug_bounds(id).expect("the row stays until the answer").origin.y
        };
        assert!(row(window, "release-file-a.log") < row(window, "release-file-b.log"));
        let request = request(BridgeReleaseFileColumn::Size, false);
        let files = vec![file("b.log"), file("a.log")];
        storage
            .release_files_read()
            .owe(Ok(KeyedDetailDelivery { id: Some(request), value: Some(files) }));
    });
    let row = |sheet: &mut Sheet, id| {
        sheet.actions.stage.input.visual.debug_bounds(id).expect("the row is drawn").origin.y
    };
    assert!(row(&mut sheet, "release-file-b.log") < row(&mut sheet, "release-file-a.log"));
    sheet.finish();
}

#[gpui::test]
async fn a_second_press_on_a_heading_reverses_the_sort(_cx: &mut TestAppContext) {
    let mut sheet = Sheet::open_with(resting(), vec![file("a.log"), file("b.log")], |_| {}).await;
    let storage = sheet.storage.clone();
    // The table opens sorted by name, so one press on it reverses the sort.
    let budget = WorkBudget::discrete("Reverse the sort by name")
        .allow_draws(3, "GPUI draws the press, the release and the sorted files");
    sheet.actions.stage.counted(budget, |window| {
        window.click("release-files-name");
        window.visual.run_until_parked();
        let request = request(BridgeReleaseFileColumn::Name, true);
        let files = vec![file("b.log"), file("a.log")];
        storage
            .release_files_read()
            .owe(Ok(KeyedDetailDelivery { id: Some(request), value: Some(files) }));
    });
    let row = |sheet: &mut Sheet, id| {
        sheet.actions.stage.input.visual.debug_bounds(id).expect("the row is drawn").origin.y
    };
    assert!(row(&mut sheet, "release-file-b.log") < row(&mut sheet, "release-file-a.log"));
    sheet.finish();
}

#[gpui::test]
async fn scrolling_the_storage_sheets_files_reads_no_file(_cx: &mut TestAppContext) {
    let files = (0..200).map(|number| file(&format!("{number:03}.log"))).collect();
    let mut sheet = Sheet::open_with(resting(), files, |_| {}).await;
    let before = sheet.actions.stage.app.host.line.calls().len();
    let over = sheet.actions.stage.input.visual.debug_bounds("release-file-table");
    let over = over.expect("the table is drawn").center();
    sheet.actions.stage.input("Scroll the files", |window| {
        window.wheel(over, point(0., -20.));
    });
    assert!(!sheet.shows("release-file-000.log"), "the list scrolled");
    assert_eq!(sheet.actions.stage.app.host.line.calls().len(), before);
    sheet.finish();
}

#[gpui::test]
async fn retry_reads_the_files_again(_cx: &mut TestAppContext) {
    let mut sheet = Sheet::open(resting()).await;
    let storage = sheet.storage.clone();
    sheet.actions.stage.counted(storage_sheet_answer("Fail the files' read"), |_| {
        let category = BridgeErrorCategory::DatabaseBusy;
        let busy = BridgeError::diagnostic(category, "database is locked");
        storage.release_files_read().owe(Err(busy));
    });
    assert!(!sheet.shows("release-file-table"));
    let storage = sheet.storage.clone();
    let budget = WorkBudget::discrete("Retry the files' read")
        .allow_draws(3, "GPUI draws the press, the release and the files");
    sheet.actions.stage.counted(budget, |window| {
        window.click("release-files-retry");
        window.visual.run_until_parked();
        let files = vec![file("a.log")];
        storage.release_files_read().owe(Ok(KeyedDetailDelivery {
            id: Some(first_files_request(RELEASE)),
            value: Some(files),
        }));
    });
    assert!(sheet.shows("release-file-a.log"));
    sheet.finish();
}

const READS: [&str; 2] =
    ["subscribe_release_storage_band.cancel", "subscribe_release_files.cancel"];

#[gpui::test]
async fn done_closes_the_storage_sheet_and_its_reads(_cx: &mut TestAppContext) {
    let mut sheet = Sheet::open(resting()).await;
    sheet.click("Press Done", "storage-done");
    assert!(!sheet.shows("sheet"));
    assert_eq!(sheet.actions.calls(&READS).len(), 2);
    sheet.finish();
}

#[gpui::test]
async fn escape_closes_the_storage_sheet(_cx: &mut TestAppContext) {
    let mut sheet = Sheet::open(resting()).await;
    sheet.actions.stage.input("Press Escape", |window| window.shortcut("escape"));
    assert!(!sheet.shows("sheet"));
    sheet.finish();
}

/// A screen reader reads the sheet's parts in the order they show, and the keys start on Done
/// and go on through the actions to the table's headings.
#[gpui::test]
async fn a_screen_reader_reads_the_storage_sheet_in_order(_cx: &mut TestAppContext) {
    let mut sheet = Sheet::open_with(resting(), vec![file("a.log")], |_| {}).await;
    let window = &mut sheet.actions.stage;
    window.input.activate_accessibility();
    window.app.settle().unwrap();
    assert_eq!(window.input.accessible_node("Dialog", "Storage")["aria"]["role"], "Dialog");
    let read: Vec<_> = window
        .input
        .read_in_order()
        .into_iter()
        .filter_map(|node| {
            let aria = &node["aria"];
            let name = aria["label"].as_str().or_else(|| aria["value"].as_str())?;
            Some(format!("{}: {name}", aria["role"].as_str()?))
        })
        .collect();
    assert_eq!(
        read,
        [
            "Dialog: Storage",
            "Label: Storage",
            "Button: Done",
            "Label: Local",
            "Button: Move to cloud",
            "Button: Export…",
            "Button: Save as…",
            "Label: Files",
            "ColumnHeader: Name",
            "ColumnHeader: Audio",
            "ColumnHeader: Size",
            "ColumnHeader: Kind",
            "Cell: a.log",
            "Cell: 2 KB",
            "Cell: text/plain",
        ]
    );
    let focused = |window: &mut bae_gpui_app_test_support::HarnessWindow| {
        window.focused_aria()["label"].as_str().unwrap_or_default().to_owned()
    };
    let mut reached = vec![focused(&mut window.input)];
    for _ in 0..6 {
        window.input.shortcut("tab");
        window.app.settle().unwrap();
        reached.push(focused(&mut window.input));
    }
    assert_eq!(reached, ["Done", "Move to cloud", "Export…", "Save as…", "Name", "Size", "Kind"]);
    sheet.finish();
}

const ORIGINAL: &str = "01 Harbor Lights.flac";

/// The sheet of a release that this computer keeps, whose first original is missing, where core
/// answers `original` for the place of its file.
async fn missing_original(original: Result<Option<Vec<u8>>, BridgeError>) -> Sheet {
    let unavailable = BridgeUnavailableOriginals {
        problem: BridgeOriginalProblem::Missing,
        file_name: ORIGINAL.into(),
        files: 1,
    };
    let state = BridgeReleaseStorageState::OnThisComputer { unavailable: Some(unavailable) };
    let script = |editor: &mut FakeReleaseEditor| editor.original = original;
    Sheet::open_with(band(state, &[]), Vec::new(), script).await
}

#[gpui::test]
async fn a_missing_original_shows_its_place_in_the_file_manager(_cx: &mut TestAppContext) {
    let mut sheet = missing_original(Ok(Some(b"/music/Low Tide Hours".to_vec()))).await;
    let words = sheet.words();
    assert!(words.iter().any(|word| word == "On this computer"), "{words:?}");
    let words = words.join(" ");
    let advice = "Put it back in its folder, or connect the drive it is on.";
    for line in [format!("{ORIGINAL} is missing").as_str(), advice] {
        assert!(words.contains(line), "{line:?} in {words}");
    }

    sheet.click("Show the original", "storage-original-action");
    assert_eq!(sheet.arguments("original_place"), [format!("{RELEASE}, {ORIGINAL}")]);
    assert_eq!(*sheet.actions.file_manager.shown.borrow(), [b"/music/Low Tide Hours".to_vec()]);
    assert_eq!(sheet.actions.error(), None);
    sheet.finish();
}

#[gpui::test]
async fn a_file_manager_that_does_not_open_says_so(_cx: &mut TestAppContext) {
    let mut sheet = missing_original(Ok(Some(b"/music".to_vec()))).await;
    *sheet.actions.file_manager.answer.borrow_mut() = Err(FileManagerError::Failed);
    sheet.click("Show the original", "storage-original-action");
    assert!(sheet.actions.error().is_some());
    sheet.finish();
}

#[gpui::test]
async fn an_original_of_a_release_that_left_says_so(_cx: &mut TestAppContext) {
    let mut sheet = missing_original(Ok(None)).await;
    sheet.click("Show the original", "storage-original-action");
    let line = "This release is no longer in the library.";
    assert_eq!(sheet.actions.error().as_deref(), Some(line));
    assert!(sheet.actions.file_manager.shown.borrow().is_empty());
    sheet.finish();
}

#[gpui::test]
async fn the_sheet_names_the_computer_that_keeps_the_library(_cx: &mut TestAppContext) {
    let state = BridgeReleaseStorageState::InStorage { pinned: false };
    let mut sheet = Sheet::open(band(state, &[BridgeReleaseStorageAction::Pin])).await;
    let home = sheet.actions.home.clone();
    sheet.actions.stage.update("Keep the library on Ana's Mac", move |_, _, cx| {
        home.update(cx, |home, cx| {
            *home = LibraryHome::Computer("Ana’s Mac".into());
            cx.notify();
        });
    });
    let words = sheet.words();
    assert!(words.iter().any(|word| word == "On Ana’s Mac"), "{words:?}");
    assert!(!words.iter().any(|word| word == "In cloud"), "{words:?}");
    sheet.finish();
}
