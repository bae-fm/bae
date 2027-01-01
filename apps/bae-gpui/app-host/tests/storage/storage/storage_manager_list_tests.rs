use std::sync::Arc;

use bae_gpui_bae_kit::{
    bridge_media_terms, strings::DesktopTimeZone, BridgeError, BridgeErrorCategory,
    BridgeMediaCount, BridgeMedium, BridgeReleaseQueueRun, BridgeReleaseUploadTransfer,
    BridgeStorageFilter, BridgeStorageRow, BridgeStorageRowStatus, BridgeStorageSortField,
    BridgeTransfersFastValue, BridgeTransfersFastValueChange, BridgeUploadBar,
    BridgeUploadQueueRun, BridgeUploadQueueWait, BridgeUploadStep, LibraryHome,
};
use bae_gpui_bae_kit_services::StorageListRequest;
use bae_gpui_work_budgets::{storage_manager_arrow, WorkBudget};
use gpui::{point, px, ScrollDelta, ScrollEvent, TestAppContext};

use super::window_stage::{answered, hand_on, id, rows, WindowStage};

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

#[gpui::test]
async fn a_release_with_no_media_has_no_media_text(_cx: &mut TestAppContext) {
    let mut listed = releases(&[1, 2]);
    let cds = BridgeMediaCount { medium: BridgeMedium::Cd, count: 2 };
    listed[0].release.media_terms = Some(bridge_media_terms(vec![cds]));

    let (mut stage, _rows) = WindowStage::listing(listed).await;

    let texts = stage.window.input.painted_texts();
    let dashes: Vec<_> = texts.iter().filter(|(text, _)| text == "\u{2014}").collect();
    assert_eq!(dashes.len(), 1, "{texts:?}");
    let with_media = stage.bounds_of("2\u{d7}CD");
    assert_eq!(dashes[0].1.left(), with_media.left(), "the dash is in the Media column");
    assert!(dashes[0].1.top() > with_media.top(), "the dash is in the second release's row");
    stage.finish();
}

#[gpui::test]
async fn filters_by_text(_cx: &mut TestAppContext) {
    let mut stage = open(|request| match request.search.as_str() {
        "04" => releases(&[4]),
        _ => releases(&[1, 2, 3, 4]),
    })
    .await;
    stage.window.input("Put the caret in the Filter field", |input| input.click("storage-search"));

    stage.ask("Type a digit", |input| input.type_text("0"));
    stage.ask("Type another digit", |input| input.type_text("4"));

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

    stage.ask("Choose the Cloud segment", |input| input.click("cloud"));

    assert_eq!(stage.shown_titles(), ["Album 02", "Album 03"]);
    stage.finish();
}

#[gpui::test]
async fn a_library_that_this_computer_starts_to_keep_shows_each_release(_cx: &mut TestAppContext) {
    let mut stage = open(|request| match request.filter {
        BridgeStorageFilter::Remote => releases(&[2, 3]),
        _ => releases(&[1, 2, 3, 4]),
    })
    .await;
    let keep = |stage: &mut WindowStage, home: LibraryHome| {
        let place = stage.home.clone();
        stage.ask("Keep the library on a computer", |input| {
            input.visual.update(|_, cx| {
                place.update(cx, |place, cx| {
                    *place = home;
                    cx.notify();
                })
            })
        });
    };
    keep(&mut stage, LibraryHome::Computer("Ana’s Mac".into()));
    let words = stage.window.input.painted_words();
    assert!(words.iter().any(|word| word == "Ana’s Mac"), "{words:?}");
    assert!(!words.iter().any(|word| word == "Cloud"), "{words:?}");
    stage.ask("Choose the computer's segment", |input| input.click("cloud"));
    assert_eq!(stage.shown_titles(), ["Album 02", "Album 03"]);

    keep(&mut stage, LibraryHome::ThisComputer);
    assert_eq!(stage.shown_titles(), ["Album 01", "Album 02", "Album 03", "Album 04"]);
    for segment in ["all", "local", "cloud"] {
        assert!(stage.window.input.visual.debug_bounds(segment).is_none(), "{segment}");
    }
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

    stage
        .ask("Sort by size", |input| input.visual.simulate_click(heading, gpui::Modifiers::none()));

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
    stage.ask("Sort by the files' count", |input| {
        input.visual.simulate_click(files, gpui::Modifiers::none())
    });

    let budget = WorkBudget::discrete("Tab to the next heading")
        .allow_draws(2, "The focus moves to the Size heading, which rings it");
    stage.window.counted(budget, |input| input.shortcut("tab"));
    stage.ask("Press Space on the Size heading", |input| input.press_space());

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

/// A release of its own for each `number`, titled by it.
fn numbered(number: usize) -> BridgeStorageRow {
    let mut row = rows()[0].clone();
    row.release.id = format!("rel-row-{number}");
    row.album.title = format!("Album {number:02}");
    row
}

#[gpui::test]
async fn a_release_that_arrives_above_after_a_sort_moves_no_row(_cx: &mut TestAppContext) {
    let (mut stage, listed) = WindowStage::listing((1..=40).map(numbered).collect()).await;
    let heading = stage.point_of("Size");
    stage
        .ask("Sort by size", |input| input.visual.simulate_click(heading, gpui::Modifiers::none()));
    let top = stage.bounds_of("Album 01");

    listed.lock().unwrap().insert(0, numbered(0));
    stage.storage.list_changed();
    stage.window.app.settle().unwrap();

    assert_eq!(stage.bounds_of("Album 01"), top);
    stage.finish();
}

#[gpui::test]
async fn releases_that_arrive_above_leave_the_top_row_in_place(_cx: &mut TestAppContext) {
    let (mut stage, listed) = WindowStage::listing((1..=40).map(numbered).collect()).await;
    let pitch = stage.bounds_of("Album 02").top() - stage.bounds_of("Album 01").top();
    let over = stage.point_of("Date added") + point(px(0.), px(100.));
    stage.window.input.visual.simulate_event(ScrollEvent {
        position: over,
        delta: ScrollDelta::Pixels(point(px(0.), -(pitch * 10.5))),
        ..Default::default()
    });
    stage.window.app.settle().unwrap();
    let before = stage.window.input.placed_texts("Album ");
    assert_eq!(before[0].0, "Album 11", "{before:?}");

    listed.lock().unwrap().splice(0..0, (101..=105).map(numbered));
    stage.storage.list_changed();
    stage.window.app.settle().unwrap();

    assert_eq!(stage.window.input.placed_texts("Album "), before);
    stage.finish();
}

#[gpui::test]
async fn storage_rows_ahead_of_their_count_move_no_row_at_the_end(_cx: &mut TestAppContext) {
    let (mut stage, listed) = WindowStage::listing((1..=40).map(numbered).collect()).await;
    let over = stage.point_of("Date added") + point(px(0.), px(100.));
    stage.window.input.wheel(over, point(0., -100_000.));
    stage.window.app.settle().unwrap();
    let before = stage.window.input.placed_texts("Album ");
    assert_eq!(before.last().map(|(title, _)| title.as_str()), Some("Album 40"), "{before:?}");

    let line = stage.window.app.host.line.clone();
    line.hold("subscribe_list_count");
    listed.lock().unwrap().insert(0, numbered(0));
    stage.storage.list_changed();
    stage.window.app.cx.run_until_parked();
    assert!(line.hand_on("subscribe_list_view"), "the rows owe no answer");
    stage.window.app.cx.run_until_parked();
    assert_eq!(stage.window.input.placed_texts("Album "), before);
    line.release("subscribe_list_count");
    stage.window.app.settle().unwrap();

    assert_eq!(stage.window.input.placed_texts("Album "), before);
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
        downloads.owe(Ok(Some(BridgeReleaseQueueRun { wait: None, paused: false, active: None })));
        hand_on(input, &line);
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
async fn says_no_releases_in_the_cloud(_cx: &mut TestAppContext) {
    let mut stage = open(|request| match request.filter {
        BridgeStorageFilter::Remote => Vec::new(),
        _ => releases(&[1, 2]),
    })
    .await;

    stage.ask("Choose the Cloud segment", |input| input.click("cloud"));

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

    stage.ask("Choose the Cloud segment", |input| input.click("cloud"));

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
    stage.click_release("Album 02", gpui::Modifiers::none(), answered(&[2]), 1);
    let heading = stage.point_of("Size");
    stage.ask_answering("Sort by size", &[2], |input| {
        input.visual.simulate_click(heading, gpui::Modifiers::none())
    });

    let storage = stage.storage.clone();
    let line = stage.window.app.host.line.clone();
    let budget = storage_manager_arrow("Select with the keyboard");
    stage.window.counted(budget, |input| {
        input.shortcut("down");
        hand_on(input, &line);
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
        uploads.owe(Ok(Some(BridgeUploadQueueRun { wait, paused: false })));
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
