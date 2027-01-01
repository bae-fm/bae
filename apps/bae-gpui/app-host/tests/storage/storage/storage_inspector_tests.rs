use std::any::type_name;

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    BridgeDownloadState, BridgeError, BridgeErrorCategory, BridgeFileProblem, BridgeFileUpload,
    BridgeOriginalProblem, BridgeOutputState, BridgePendingReason, BridgePendingWait,
    BridgeStorageInspector, BridgeStorageInspectorFile, BridgeStorageInspectorTransfer,
    BridgeUnavailableOriginals, BridgeUploadFileState,
};
use bae_gpui_bae_kit_services::KeyedDetailDelivery;
use bae_gpui_components::GpuiProgressRing;
use bae_gpui_fake_core::FakeDownloadAnswers;
use bae_gpui_storage_manager::GpuiFileRow;
use bae_gpui_work_budgets::{WorkBudget, GLIDE_AT_60_HZ_DRAWS};
use gpui::TestAppContext;

use super::inspector_window::{
    details, export, file, inspector, move_failed, pin, push_share, select_file, sending, upload,
    InspectorTest, RELEASE,
};
use super::window_stage::hand_on;
use crate::storage_fixtures::missing_original;

const FULL_DISK_CAUSE: &str = "No space left on device (os error 28)";
/// What the app says of a read of the library that failed, under a list.
const DATABASE_WORDS: &str = "Something went wrong reading your library.";

/// A transfer's failure for a full disk.
fn full_disk() -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::DiskFull, FULL_DISK_CAUSE)
}

/// A waiting file's help tag says why it waits, which its row's name leaves out. A stopped
/// file's name already says what its help tag does.
#[gpui::test]
async fn a_file_row_describes_why_it_waits(_cx: &mut TestAppContext) {
    let reason = BridgePendingReason {
        key: "core.pending.reason.storage".into(),
        detail: None,
        causes: Vec::new(),
    };
    let waiting = BridgeStorageInspectorFile {
        upload: Some(BridgeFileUpload {
            file_id: "one".into(),
            state: BridgeUploadFileState::Waiting,
            pending: Some(BridgePendingWait { reason }),
        }),
        ..file("one")
    };
    let stopped = BridgeStorageInspectorFile {
        problem: Some(BridgeFileProblem::OriginalChanged),
        ..file("two")
    };
    let mut test = InspectorTest::open(inspector(Vec::new(), vec![waiting, stopped])).await;
    test.view.input.activate_accessibility();
    test.view.app.settle().unwrap();
    let mut row = |name: &str| {
        let rows = test.view.input.read_aria().into_iter();
        let mut named = rows.filter(|node| {
            node["role"] == "Button" && node["label"].as_str().is_some_and(|l| l.contains(name))
        });
        named.next().expect("the file has a row")
    };
    let waiting = row("one.flac");
    assert!(waiting["description"].is_string(), "{waiting}");
    let stopped = row("two.flac");
    assert!(stopped["description"].is_null(), "{stopped}");
    test.finish();
}

#[gpui::test]
async fn a_late_file_answer_shows_nothing(_cx: &mut TestAppContext) {
    let mut test = InspectorTest::open(inspector(Vec::new(), vec![file("one"), file("two")])).await;
    let (line, storage) = (test.view.app.host.line.clone(), test.storage.clone());
    let selected = test.inspector.clone();
    let answer =
        |id: &str| Ok(KeyedDetailDelivery { id: Some(id.into()), value: Some(details(id)) });
    let budget = WorkBudget::discrete("Select a second file before the first one answers")
        .allow_draws(6, "GPUI draws each press and release and the second file's details");
    test.view.counted(budget, |input| {
        input.click("file:one");
        input.click("file:two");
        storage.file_read().owe(answer("one"));
        hand_on(input, &line);
        assert!(input.visual.debug_bounds("storage-file-close").is_none());
        assert!(selected.read_with(&input.visual, |inspector, _| inspector.file().is_none()));
        storage.file_read().owe(answer("two"));
    });
    assert!(test.view.input.visual.debug_bounds("storage-file-close").is_some());
    test.view.input("Close the details", |window| window.click("storage-file-close"));
    assert!(test.view.input.visual.debug_bounds("storage-file-close").is_none());
    drop(selected);
    test.finish();
}

#[gpui::test]
async fn the_file_details_stay_until_the_next_file_answers(_cx: &mut TestAppContext) {
    let mut test = InspectorTest::open(inspector(Vec::new(), vec![file("one"), file("two")])).await;
    select(&mut test, "Select a file", |input| input.click("file:one"), "one");
    let (line, storage) = (test.view.app.host.line.clone(), test.storage.clone());
    let selected = test.inspector.clone();
    let budget = WorkBudget::discrete("Select a second file with the first one's details open")
        .allow_draws(4, "GPUI draws the press, the release and the second file's details");
    test.view.counted(budget, |input| {
        input.click("file:two");
        assert!(input.visual.debug_bounds("storage-file-close").is_some());
        let detailed = selected
            .read_with(&input.visual, |inspector, _| inspector.file().map(|file| file.id.clone()));
        assert_eq!(detailed.as_deref(), Some("one"));
        storage
            .file_read()
            .owe(Ok(KeyedDetailDelivery { id: Some("two".into()), value: Some(details("two")) }));
        hand_on(input, &line);
    });
    let detailed = test
        .inspector
        .read_with(&test.view.app.cx, |inspector, _| inspector.file().map(|file| file.id.clone()));
    assert_eq!(detailed.as_deref(), Some("two"));
    drop(selected);
    test.finish();
}

/// The inspector of two files, where the read of the second one's details failed with the first
/// one's on the pane.
async fn second_file_unread() -> InspectorTest {
    let mut test = InspectorTest::open(inspector(Vec::new(), vec![file("one"), file("two")])).await;
    select(&mut test, "Select a file", |input| input.click("file:one"), "one");
    let (line, storage) = (test.view.app.host.line.clone(), test.storage.clone());
    let budget = WorkBudget::discrete("Select a file that cannot be read")
        .allow_draws(4, "GPUI draws the press, the release and why the read failed");
    test.view.counted(budget, |input| {
        input.click("file:two");
        let failure = BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "The read failed");
        storage.file_read().owe(Err(failure));
        hand_on(input, &line);
    });
    test
}

#[gpui::test]
async fn a_file_that_cannot_be_read_drops_the_details(_cx: &mut TestAppContext) {
    let mut test = second_file_unread().await;
    assert!(test.view.input.visual.debug_bounds("storage-file-close").is_none());
    assert!(test.view.paints(DATABASE_WORDS));
    assert!(test.view.input.visual.debug_bounds("file:one").is_some(), "the list stays");
    test.finish();
}

#[gpui::test]
async fn retry_reads_a_failed_file_again(_cx: &mut TestAppContext) {
    let mut test = second_file_unread().await;
    let (line, storage) = (test.view.app.host.line.clone(), test.storage.clone());
    let budget = WorkBudget::discrete("Read the file again")
        .allow_draws(4, "GPUI draws the press, the release and the file's details");
    test.view.counted(budget, |input| {
        input.click("storage-file-failed-retry");
        input.visual.run_until_parked();
        let asked = line.arguments("subscribe_storage_file.set_request");
        assert_eq!(asked, [r#""one""#, r#""two""#, r#""two""#]);
        storage
            .file_read()
            .owe(Ok(KeyedDetailDelivery { id: Some("two".into()), value: Some(details("two")) }));
        hand_on(input, &line);
    });
    assert!(test.view.input.visual.debug_bounds("storage-file-close").is_some());
    assert!(!test.view.paints(DATABASE_WORDS));
    test.finish();
}

#[gpui::test]
async fn a_release_that_is_gone_deselects_the_file(_cx: &mut TestAppContext) {
    let listed = inspector(Vec::new(), vec![file("one"), file("two")]);
    let mut test = InspectorTest::open(listed.clone()).await;
    select(&mut test, "Select a file", |input| input.click("file:one"), "one");
    let storage = test.storage.clone();

    let budget = WorkBudget::discrete("The library no longer holds the release");
    test.view.counted(budget, |input| {
        storage.answer_inspector(None);
        input.visual.run_until_parked();
    });
    assert!(test.view.input.visual.debug_bounds("storage-file-close").is_none());
    // The release listed again shows no file picked.
    test.counted_delivery("The release is listed again", listed);

    let picked = test
        .inspector
        .read_with(&test.view.app.cx, |inspector, _| inspector.file_id().map(str::to_owned));
    assert_eq!(picked, None);
    assert!(test.view.input.visual.debug_bounds("storage-file-close").is_none());
    test.finish();
}

#[gpui::test]
async fn a_release_that_is_gone_after_a_failed_read_deselects_the_file(_cx: &mut TestAppContext) {
    let listed = inspector(Vec::new(), vec![file("one"), file("two")]);
    let mut test = InspectorTest::open(listed.clone()).await;
    select(&mut test, "Select a file", |input| input.click("file:one"), "one");
    let storage = test.storage.clone();
    let budget = WorkBudget::discrete("The read of the release fails");
    test.view.counted(budget, |input| {
        let failure = BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "The read failed");
        storage.inspector_read().owe(Err(failure));
        input.visual.run_until_parked();
    });

    let budget = WorkBudget::discrete("The library no longer holds the release");
    test.view.counted(budget, |input| {
        storage.answer_inspector(None);
        input.visual.run_until_parked();
    });
    // The release listed again shows no file picked.
    test.counted_delivery("The release is listed again", listed);

    let picked = test
        .inspector
        .read_with(&test.view.app.cx, |inspector, _| inspector.file_id().map(str::to_owned));
    assert_eq!(picked, None);
    assert!(test.view.input.visual.debug_bounds("storage-file-close").is_none());
    test.finish();
}

#[gpui::test]
async fn a_pushed_share_renders_that_ring_alone(_cx: &mut TestAppContext) {
    let files = vec![sending("one"), sending("two"), file("three")];
    let mut test = InspectorTest::open(inspector(Vec::new(), files)).await;
    test.view.app.cx.update(|cx| cx.set_reduce_motion(false));
    let shares = test.shares.clone();
    push_share(&shares, "one", 0.25);
    test.view.app.settle().unwrap();

    let counts = test.view.app.counted(
        WorkBudget::discrete("Glide one file's ring")
            .allow_draws(GLIDE_AT_60_HZ_DRAWS, "A quarter-second glide includes its endpoints"),
        |_| push_share(&shares, "one", 0.75),
    );
    // The number of views of the type `view` that rendered, and of their renders.
    let renders = |view: &str| {
        let renders: Vec<_> = counts
            .values()
            .filter_map(|window| window.renders.get(view))
            .flat_map(|views| views.values().copied().filter(|&count| count > 0))
            .collect();
        (renders.len(), renders.iter().sum::<usize>())
    };
    let (rings, ring_renders) = renders(type_name::<GpuiProgressRing>());
    assert_eq!(rings, 1, "the ring of the pushed share alone renders");
    assert!(ring_renders > 1, "the ring glides");
    assert_eq!(renders(type_name::<GpuiFileRow>()).0, 1, "the ring's row alone redraws it");
    test.finish();
}

/// [`select_file`] in the window of `test`.
fn select(
    test: &mut InspectorTest,
    label: &'static str,
    act: impl FnOnce(&mut HarnessWindow),
    id: &str,
) {
    select_file(&mut test.view, &test.storage, label, act, id);
}

/// The names of the file rows the window shows picked. The read activates the window's
/// accessibility tree, so a test asks after its measured work.
fn picked_files(test: &mut InspectorTest) -> Vec<String> {
    test.view.input.activate_accessibility();
    test.view.app.settle().unwrap();
    let tree = test.view.input.tree();
    let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
    nodes
        .values()
        .filter(|node| node["aria"]["role"] == "Button" && node["aria"]["selected"] == true)
        .map(|node| node["aria"]["label"].as_str().expect("a file row has a name").to_owned())
        .collect()
}

#[gpui::test]
async fn a_down_arrow_picks_the_next_file(_cx: &mut TestAppContext) {
    let mut test = InspectorTest::open(inspector(Vec::new(), vec![file("one"), file("two")])).await;
    select(&mut test, "Click the first file", |input| input.click("file:one"), "one");
    select(&mut test, "Press the down arrow", |input| input.shortcut("down"), "two");
    assert_eq!(picked_files(&mut test), ["two.flac, 34.1 MB"]);
    test.finish();
}

#[gpui::test]
async fn an_up_arrow_picks_the_file_before(_cx: &mut TestAppContext) {
    let mut test = InspectorTest::open(inspector(Vec::new(), vec![file("one"), file("two")])).await;
    select(&mut test, "Click the second file", |input| input.click("file:two"), "two");
    select(&mut test, "Press the up arrow", |input| input.shortcut("up"), "one");
    assert_eq!(picked_files(&mut test), ["one.flac, 34.1 MB"]);
    test.finish();
}

/// Press the control `id` of the inspector that shows `transfer`, which sends `command` about
/// the release once.
async fn press(
    transfer: BridgeStorageInspectorTransfer,
    id: &'static str,
    command: &str,
    answers: FakeDownloadAnswers,
) {
    pressed(transfer, id, command, answers).await.finish();
}

/// [`press`] that returns the window, for a test that checks more after the press.
async fn pressed(
    transfer: BridgeStorageInspectorTransfer,
    id: &'static str,
    command: &str,
    answers: FakeDownloadAnswers,
) -> InspectorTest {
    let mut test = InspectorTest::open(inspector(vec![transfer], vec![file("track")])).await;
    test.library.answer_downloads(|supplied| *supplied = answers);
    let line = test.view.app.host.line.clone();
    test.view.input("Press a transfer's button", |window| window.click(id));
    let sent = line.arguments(command);
    assert_eq!(sent.len(), 1, "{:?}", line.calls());
    assert_eq!(sent[0], RELEASE);
    test
}

#[gpui::test]
async fn cancel_cancels_a_running_pin(_cx: &mut TestAppContext) {
    let active = pin(BridgeDownloadState::Active);
    let answers = FakeDownloadAnswers { cancel: Some(Ok(())), ..Default::default() };
    press(active, "storage-cancel-download", "cancel_download", answers).await;
}

#[gpui::test]
async fn retry_retries_a_failed_pin(_cx: &mut TestAppContext) {
    let failed = pin(BridgeDownloadState::Failed { error: full_disk() });
    let answers = FakeDownloadAnswers { retry: Some(Ok(())), ..Default::default() };
    press(failed, "storage-failed-download-action", "retry_download", answers).await;
}

#[gpui::test]
async fn retry_asks_again_for_a_pin_that_waits_for_an_original(_cx: &mut TestAppContext) {
    let waiting = pin(BridgeDownloadState::Waiting { original: missing_original() });
    let answers = FakeDownloadAnswers { retry: Some(Ok(())), ..Default::default() };
    let mut test = pressed(waiting, "storage-waiting-pin-action", "retry_download", answers).await;
    assert!(test.view.paints("Waiting to pin"));
    assert!(test.view.paints("01 Harbor Lights.flac is missing on Studio Mac."));
    test.finish();
}

#[gpui::test]
async fn cancel_removes_a_failed_pin(_cx: &mut TestAppContext) {
    let failed = pin(BridgeDownloadState::Failed { error: full_disk() });
    let answers = FakeDownloadAnswers { cancel: Some(Ok(())), ..Default::default() };
    press(failed, "storage-failed-download-cancel", "cancel_download", answers).await;
}

#[gpui::test]
async fn cancel_removes_a_failed_export(_cx: &mut TestAppContext) {
    let failed = export(BridgeOutputState::Failed { error: full_disk() });
    press(failed, "storage-cancel-output", "cancel_output", Default::default()).await;
}

#[gpui::test]
async fn failed_export_cancels_from_its_notice(_cx: &mut TestAppContext) {
    let failed = export(BridgeOutputState::Failed { error: full_disk() });
    let mut test =
        pressed(failed, "storage-output-notice-cancel", "cancel_output", Default::default()).await;
    test.counted_delivery("The export is cancelled", inspector(Vec::new(), vec![file("track")]));
    assert!(!test.view.paints("Export failed"));
    assert!(!test.view.paints("Cancel it, then try again."));
    test.finish();
}

#[gpui::test]
async fn failed_export_opens_its_error_behind_details(_cx: &mut TestAppContext) {
    let failed = export(BridgeOutputState::Failed { error: full_disk() });
    let mut test = InspectorTest::open(inspector(vec![failed], vec![file("track")])).await;
    assert!(test.view.paints("Export failed"));
    assert!(test.view.paints("Cancel it, then try again."));
    let words = test.view.input.painted_words();
    assert!(!words.iter().any(|words| words.contains(FULL_DISK_CAUSE)), "{words:?}");
    let budget = WorkBudget::discrete("Show a failed export's details")
        .allow_draws(3, "The alert draws its bundled icon when the image decoder delivers it");
    test.view.counted(budget, |window| window.click("storage-output-notice-details"));
    assert!(test.view.input.visual.debug_bounds("alert-causes").is_some());
    let causes = format!("There is no space left. Free up some space.\n{FULL_DISK_CAUSE}");
    // The alert keeps the last two words of each line together with a no-break space.
    let words = test.view.input.painted_words();
    assert!(words.iter().any(|words| words.replace('\u{a0}', " ") == causes), "{words:?}");
    test.view.input.click("alert-copy");
    let copied = test.view.input.visual.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied, Some(causes));
    assert!(test.view.app.host.line.arguments("cancel_output").is_empty());
    test.finish();
}

#[gpui::test]
async fn details_keep_a_pressed_row_in_view(_cx: &mut TestAppContext) {
    let files = (0..40).map(|index| file(&format!("f{index:02}"))).collect();
    let mut test = InspectorTest::open(inspector(Vec::new(), files)).await;

    // The window ends inside the nineteenth row, where the details open.
    let row = test.view.input.visual.debug_bounds("file:f18").expect("the row is partly in view");
    let window = test.view.input.visual.update(|window, _| window.viewport_size());
    assert!(row.bottom() > window.height, "the window cuts the row off: {row:?}");
    select(&mut test, "Press a partly shown row", |input| input.click("file:f18"), "f18");

    assert!(test.view.input.visual.debug_bounds("file:f18").is_some());
    test.finish();
}

#[gpui::test]
async fn cancel_cancels_an_upload(_cx: &mut TestAppContext) {
    press(upload(None), "storage-cancel-upload", "cancel_release_transition", Default::default())
        .await;
}

#[gpui::test]
async fn cancel_upload_ends_a_failed_move(_cx: &mut TestAppContext) {
    let failed = move_failed("Track.flac");
    press(failed, "storage-failed-move-action", "cancel_release_transition", Default::default())
        .await;
}

#[gpui::test]
async fn arrows_at_the_ends_and_past_the_shown_rows_keep_the_keys(_cx: &mut TestAppContext) {
    let names: Vec<_> = (0..40).map(|index| format!("f{index:02}")).collect();
    let files = names.iter().map(|name| file(name)).collect();
    let mut test = InspectorTest::open(inspector(Vec::new(), files)).await;
    let selected = test.inspector.clone();
    let shown = |test: &InspectorTest| {
        selected.read_with(&test.view.app.cx, |inspector, _| inspector.file_id().map(str::to_owned))
    };
    select(&mut test, "Click a file", |input| input.click("file:f15"), "f15");
    let down = |test: &mut InspectorTest, index: usize| {
        let id = format!("f{index:02}");
        select(test, "Press the down arrow", |input| input.shortcut("down"), &id);
    };
    let row_shows =
        |test: &mut InspectorTest, row| test.view.input.visual.debug_bounds(row).is_some();
    for index in 16..=25 {
        down(&mut test, index);
    }
    assert_eq!(shown(&test).as_deref(), Some("f25"));
    assert!(row_shows(&mut test, "file:f25"), "the list follows the keys as it scrolls");
    select(&mut test, "Press the up arrow", |input| input.shortcut("up"), "f24");
    assert_eq!(shown(&test).as_deref(), Some("f24"));
    assert!(row_shows(&mut test, "file:f24"));
    for index in 25..=39 {
        down(&mut test, index);
    }
    test.view.input("Press the down arrow on the last file", |window| window.shortcut("down"));
    assert_eq!(shown(&test).as_deref(), Some("f39"), "the last file is the end");
    assert!(row_shows(&mut test, "file:f39"));
    assert!(!row_shows(&mut test, "file:f00"), "the list scrolled away from its start");

    test.view.input.activate_accessibility();
    let tree = test.view.input.tree();
    let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
    let selected_rows: Vec<_> = nodes
        .values()
        .filter(|node| node["aria"]["role"] == "Button" && node["aria"]["selected"] == true)
        .map(|node| node["aria"]["label"].clone())
        .collect();
    assert_eq!(selected_rows, ["f39.flac, 34.1 MB"], "{tree}");
    drop(selected);
    test.finish();
}

#[gpui::test]
async fn the_notice_of_a_missing_original_shows_it(_cx: &mut TestAppContext) {
    let missing = BridgeUnavailableOriginals {
        problem: BridgeOriginalProblem::Missing,
        file_name: "one.flac".into(),
        files: 1,
    };
    let release = inspector(Vec::new(), vec![file("one")]);
    let release = BridgeStorageInspector { unavailable: Some(missing), ..release };
    let mut test = InspectorTest::open(release).await;
    let words = test.view.input.painted_words().join(" ");
    let advice = "Put it back in its folder, or connect the drive it is on.";
    for line in ["one.flac is missing", advice] {
        assert!(words.contains(line), "{line:?} in {words}");
    }

    test.view.input("Show the original", |window| window.click("storage-original-action"));
    assert_eq!(*test.shown_originals.borrow(), [(RELEASE.to_owned(), "one.flac".to_owned())]);
    test.finish();
}
