use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeReleaseQueueRun, BridgeReleaseUpload, BridgeReleaseUploadTransfer, BridgeStorageFilter,
    BridgeStorageRow, BridgeStorageRowStatus, BridgeStorageSortField, BridgeTransfersFastValue,
    BridgeTransfersFastValueChange, BridgeUploadActivity, BridgeUploadBar, BridgeUploadProgress,
};
use bae_gpui_bae_kit_services::StorageListRequest;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::window_stage::{answered, rows, WindowStage};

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

    let manager = stage.manager.clone();
    let budget = WorkBudget::discrete("A download starts");
    stage.window.counted(budget, |input| {
        input.visual.update(|_, cx| {
            let queues = manager.read(cx).queues().expect("the list has its queues").clone();
            queues.update(cx, |queues, cx| {
                queues.downloads = Some(BridgeReleaseQueueRun { wait: None, active: None });
                cx.notify();
            });
        });
    });

    assert_eq!(stage.calls("storage_list").len(), lists);
    assert_eq!(stage.calls("storage_list.set_visible").len(), visible);
    stage.finish();
}

#[gpui::test]
async fn pushed_progress_draws_once_and_reads_no_list(_cx: &mut TestAppContext) {
    let mut stage = open(|_| {
        let mut all = releases(&[1, 2]);
        all[0].status = BridgeStorageRowStatus::Uploading;
        all[0].release.upload = Some(BridgeReleaseUpload {
            progress: BridgeUploadProgress {
                queued: 0,
                uploading: 1,
                activity: BridgeUploadActivity::Uploading,
            },
            summary: Vec::new(),
            missing: None,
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
