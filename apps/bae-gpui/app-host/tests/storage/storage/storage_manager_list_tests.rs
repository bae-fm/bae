use std::sync::Arc;

use bae_gpui_bae_kit::{
    strings::DesktopTimeZone, BridgeError, BridgeErrorCategory, BridgeReleaseQueueRun,
    BridgeReleaseUpload, BridgeReleaseUploadTransfer, BridgeStorageFilter, BridgeStorageRow,
    BridgeStorageRowStatus, BridgeStorageSortField, BridgeTransfersFastValue,
    BridgeTransfersFastValueChange, BridgeUploadActivity, BridgeUploadBar, BridgeUploadProgress,
    BridgeUploadQueueRun, BridgeUploadQueueWait, BridgeUploadStep,
};
use bae_gpui_bae_kit_services::StorageListRequest;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::window_stage::{answered, id, rows, WindowStage};

/// The fixture's releases numbered `indexes`, in that order.
fn releases(indexes: &[usize]) -> Vec<BridgeStorageRow> {
    let all = rows();
    indexes.iter().map(|index| all[index - 1].clone()).collect()
}

async fn open(
    answers: impl Fn(&StorageListRequest) -> Vec<BridgeStorageRow> + Send + Sync + 'static,
) -> WindowStage {
    WindowStage::answering(Some(Arc::new(answers))).await
}

/// Send `input`, which asks for another list, and hand on the new list's selection answer.
fn ask(
    stage: &mut WindowStage,
    label: &'static str,
    input: impl FnOnce(&mut bae_gpui_app_test_support::HarnessWindow),
) {
    let storage = stage.storage.clone();
    let budget = WorkBudget::discrete(label)
        .allow_draws(5, "The press, the release, the list, its count and the selection's answer");
    stage.window.counted(budget, |window| {
        input(window);
        window.visual.run_until_parked();
        storage.selection_read().owe(Ok(answered(&[])));
    });
}

#[gpui::test]
async fn filters_by_text(_cx: &mut TestAppContext) {
    let mut stage = open(|request| match request.search.as_str() {
        "04" => releases(&[4]),
        _ => releases(&[1, 2, 3, 4]),
    })
    .await;
    stage.window.input("Put the caret in the Filter field", |input| input.click("storage-search"));

    ask(&mut stage, "Type a digit", |input| input.type_text("0"));
    ask(&mut stage, "Type another digit", |input| input.type_text("4"));

    assert_eq!(stage.shown_titles(), ["Album 04"]);
    stage.finish();
}

#[gpui::test]
async fn shows_cloud_releases(_cx: &mut TestAppContext) {
    let mut stage = open(|request| match request.filter {
        BridgeStorageFilter::Remote => releases(&[2, 3]),
        _ => releases(&[1, 2, 3, 4]),
    })
    .await;

    ask(&mut stage, "Choose the Cloud segment", |input| input.click("cloud"));

    assert_eq!(stage.shown_titles(), ["Album 02", "Album 03"]);
    stage.finish();
}

#[gpui::test]
async fn sorts_by_size(_cx: &mut TestAppContext) {
    let mut stage = open(|request| match request.sort.field {
        BridgeStorageSortField::TotalSize => releases(&[3, 1, 2, 4]),
        _ => releases(&[1, 2, 3, 4]),
    })
    .await;
    let heading = stage.point_of("Size");

    ask(&mut stage, "Sort by size", |input| {
        input.visual.simulate_click(heading, gpui::Modifiers::none())
    });

    assert_eq!(stage.shown_titles(), ["Album 03", "Album 01", "Album 02", "Album 04"]);
    stage.finish();
}

#[gpui::test]
async fn space_sorts_by_the_heading_tab_reaches(_cx: &mut TestAppContext) {
    let mut stage = open(|request| match request.sort.field {
        BridgeStorageSortField::TotalSize => releases(&[3, 1, 2, 4]),
        _ => releases(&[1, 2, 3, 4]),
    })
    .await;
    let files = stage.point_of("Files");
    ask(&mut stage, "Sort by the files' count", |input| {
        input.visual.simulate_click(files, gpui::Modifiers::none())
    });

    let budget = WorkBudget::discrete("Tab to the next heading")
        .allow_draws(2, "The focus moves to the Size heading, which rings it");
    stage.window.counted(budget, |input| input.shortcut("tab"));
    ask(&mut stage, "Press Space on the Size heading", |input| input.press_space());

    assert_eq!(stage.shown_titles(), ["Album 03", "Album 01", "Album 02", "Album 04"]);
    stage.finish();
}

#[gpui::test]
async fn one_scroll_step_sends_one_range(_cx: &mut TestAppContext) {
    let mut stage = open(|_| {
        (0..100)
            .map(|index| {
                let mut row = rows()[index % 4].clone();
                row.release.id = format!("rel-row-{index}");
                row
            })
            .collect()
    })
    .await;
    let over = stage.point_of("Date added") + gpui::point(gpui::px(0.), gpui::px(100.));
    let before = stage.calls("storage_list.set_visible").len();

    let budget = WorkBudget::discrete("Scroll the list one step")
        .allow_draws(2, "The step draws once, and so does the window core reads for it");
    stage.window.counted(budget, |input| input.wheel(over, gpui::point(0., -3.)));

    assert_eq!(stage.calls("storage_list.set_visible").len(), before + 1);
    stage.finish();
}

#[gpui::test]
async fn footer_queue_row_reads_no_list(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    let lists = stage.calls("storage_list").len();
    let visible = stage.calls("storage_list.set_visible").len();

    let downloads = stage.storage.download_queue_read();
    let line = stage.window.app.host.line.clone();
    let budget = WorkBudget::discrete("A download starts");
    stage.window.counted(budget, |input| {
        downloads.owe(Ok(Some(BridgeReleaseQueueRun { wait: None, active: None })));
        while line.hand_on_next() {
            input.visual.run_until_parked();
        }
    });

    assert!(stage.window.shows("pause-downloads"));
    assert_eq!(stage.calls("storage_list").len(), lists);
    assert_eq!(stage.calls("storage_list.set_visible").len(), visible);
    stage.finish();
}

#[gpui::test]
async fn pushed_progress_draws_once_and_reads_no_list(_cx: &mut TestAppContext) {
    let mut stage = open(|_| {
        let mut all = releases(&[1, 2]);
        all[0].status = BridgeStorageRowStatus::Uploading { step: BridgeUploadStep::Sending };
        all[0].release.upload = Some(BridgeReleaseUpload {
            progress: BridgeUploadProgress {
                queued: 0,
                uploading: 1,
                activity: BridgeUploadActivity::Uploading,
            },
            summary: Vec::new(),
            step: BridgeUploadStep::Sending,
        });
        all
    })
    .await;
    let uploads = stage.uploads.clone();

    let lists = stage.calls("storage_list").len();

    let budget = WorkBudget::discrete("A release's upload goes on")
        .allow_draws(1, "The chip's new fill draws once");
    stage.window.app.counted(budget, |_| {
        let bar = BridgeUploadBar { bytes_done: 50, bytes_total: 100, fraction: 0.5 };
        let transfer = BridgeReleaseUploadTransfer { bar, throughput_bps: 0 };
        uploads.owe(Ok(vec![BridgeTransfersFastValueChange {
            key: b"rel-row-1".to_vec(),
            value: Some(BridgeTransfersFastValue::ReleaseUpload { transfer }),
        }]));
    });

    assert_eq!(stage.calls("storage_list").len(), lists);
    stage.finish();
}

#[gpui::test]
async fn an_empty_list_says_it_has_no_releases(_cx: &mut TestAppContext) {
    let mut stage = open(|request| match request.filter {
        BridgeStorageFilter::Remote => Vec::new(),
        _ => releases(&[1, 2]),
    })
    .await;

    ask(&mut stage, "Choose the Cloud segment", |input| input.click("cloud"));

    stage.point_of("No releases");
    stage.finish();
}

#[gpui::test]
async fn retries_a_list_whose_first_read_failed(_cx: &mut TestAppContext) {
    let category = BridgeErrorCategory::DatabaseBusy;
    let failure = BridgeError::diagnostic(category, "database is locked".to_owned());
    let mut stage = WindowStage::opening(None, Some(failure), &[]).await;
    assert_eq!(stage.shown_titles(), [""; 0]);

    let budget = WorkBudget::discrete("Retry the list")
        .allow_draws(4, "The press, the release, the list and its count");
    stage.window.counted(budget, |input| input.click("storage-list-failure-retry"));

    assert_eq!(stage.shown_titles(), ["Album 01", "Album 02", "Album 03", "Album 04"]);
    stage.finish();
}

fn count_failure() -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::Internal, "no count".to_owned())
}

#[gpui::test]
async fn a_later_read_that_fails_is_reported_and_keeps_the_rows(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    *stage.storage.count_failure.lock().unwrap() = Some(count_failure());

    ask(&mut stage, "Choose the Cloud segment", |input| input.click("cloud"));

    assert_eq!(stage.shown_titles(), ["Album 01", "Album 02", "Album 03", "Album 04"]);
    stage.window.input.activate_accessibility();
    stage.window.app.settle().unwrap();
    assert!(stage.window.input.alert_message().is_some());
    assert_eq!(stage.errors.take().len(), 1);
    stage.finish();
}

/// The library changes, and the list's count read answers again with `failure`.
fn change(stage: &mut WindowStage, failure: Option<BridgeError>) {
    let storage = stage.storage.clone();
    let budget = WorkBudget::discrete("A write to the library")
        .allow_draws(3, "The list's answers, the alert and its picture");
    stage.window.counted(budget, |input| {
        *storage.count_failure.lock().unwrap() = failure;
        storage.list_changed();
        input.visual.run_until_parked();
    });
}

#[gpui::test]
async fn a_live_read_that_fails_again_is_reported_again(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    stage.window.input.activate_accessibility();
    change(&mut stage, Some(count_failure()));
    assert!(stage.window.input.alert_message().is_some());
    stage.window.input("Close the alert", |input| input.click("alert-answer-0"));
    change(&mut stage, None);
    assert!(stage.window.input.alert_message().is_none());

    change(&mut stage, Some(count_failure()));

    assert!(stage.window.input.alert_message().is_some());
    assert_eq!(stage.errors.take().len(), 2);
    stage.finish();
}

#[gpui::test]
async fn an_arrow_steps_from_where_a_sort_put_the_picked_row(_cx: &mut TestAppContext) {
    let mut stage = open(|request| match request.sort.field {
        BridgeStorageSortField::TotalSize => releases(&[3, 1, 2, 4]),
        _ => releases(&[1, 2, 3, 4]),
    })
    .await;
    let at = stage.point_of("Album 02");
    let storage = stage.storage.clone();
    let budget = WorkBudget::discrete("Click a release")
        .allow_draws(3, "The press, the release and the selection's answer");
    stage.window.counted(budget, |input| {
        WindowStage::press(input, at, gpui::Modifiers::none(), 1);
        input.visual.run_until_parked();
        storage.selection_read().owe(Ok(answered(&[2])));
    });
    let heading = stage.point_of("Size");
    let storage = stage.storage.clone();
    let budget = WorkBudget::discrete("Sort by size")
        .allow_draws(5, "The press, the release, the list, its count and the selection");
    stage.window.counted(budget, |input| {
        input.visual.simulate_click(heading, gpui::Modifiers::none());
        input.visual.run_until_parked();
        storage.selection_read().owe(Ok(answered(&[2])));
    });

    let storage = stage.storage.clone();
    let budget = WorkBudget::discrete("Select with the keyboard")
        .allow_draws(3, "The press, the selection and its answer");
    stage.window.counted(budget, |input| {
        input.shortcut("down");
        input.visual.run_until_parked();
        storage.selection_read().owe(Ok(answered(&[4])));
    });

    let selected = stage.calls("storage_selection.set_selected");
    assert_eq!(selected.last(), Some(&format!("[{:?}]", id(4))));
    // Album 04 stays last under the sort, one row below the picked one.
    assert_eq!(stage.selected_rows(), [3]);
    stage.finish();
}

/// How many of the window's labels hold `part`, as its last frame drew them. The accessibility
/// tree draws nothing anew, unlike a read of the painted text.
fn labels_with(stage: &mut WindowStage, part: &str) -> usize {
    let tree = stage.window.input.tree();
    let nodes = tree["nodes"].as_object().expect("GPUI reports nodes").values();
    let labels = nodes.filter_map(|node| node["aria"]["value"].as_str());
    labels.filter(|label| label.contains(part)).count()
}

#[gpui::test]
async fn a_new_time_zone_redraws_the_dates_and_the_retry_time(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    stage.window.input.activate_accessibility();
    let uploads = stage.storage.upload_queue_read();
    let budget = WorkBudget::discrete("Uploads wait to try again")
        .allow_draws(2, "The footer shows the upload queue");
    stage.window.counted(budget, |input| {
        // August 30, 2026 at 11:40 in UTC.
        let wait = Some(BridgeUploadQueueWait::Retrying { at_ms: 1_788_090_000_000 });
        uploads.owe(Ok(Some(BridgeUploadQueueRun { wait })));
        input.visual.run_until_parked();
    });
    assert_eq!(labels_with(&mut stage, "Aug 30, 2026"), 4);
    assert_eq!(labels_with(&mut stage, "11:40"), 1);

    let zone = stage.zone.clone();
    let budget = WorkBudget::discrete("The device moves to another time zone")
        .allow_draws(2, "The dates and the retry's time draw in the new zone");
    stage.window.counted(budget, |input| {
        input.visual.update(|_, cx| {
            // Fourteen hours ahead of UTC.
            let ahead = DesktopTimeZone::get("Pacific/Kiritimati").expect("a known zone");
            zone.update(cx, |zone, cx| zone.change(Some(ahead), cx));
        });
    });

    assert_eq!(labels_with(&mut stage, "Aug 31, 2026"), 4);
    assert_eq!(labels_with(&mut stage, "1:40"), 1);
    assert_eq!(labels_with(&mut stage, "11:40"), 0);
    stage.finish();
}
