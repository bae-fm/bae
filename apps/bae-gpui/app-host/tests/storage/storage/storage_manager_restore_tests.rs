use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, BridgeError, BridgeErrorCategory, BridgeStorageInspector,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::inspector_window::{file, inspector, upload, waiting_for, InspectorTest};
use crate::{component_window::enabled_within, test_strings::english};

/// Closing a sheet does not stop a write the person started there, and a failure that arrives
/// afterwards shows in an alert. The restore sheet closes by itself once its release no longer
/// waits for the file.
#[gpui::test]
async fn retrying_goes_on_after_the_sheet_closes(_cx: &mut TestAppContext) {
    let refusal = BridgeError::Diagnostic {
        category: BridgeErrorCategory::Config,
        detail: "Test refusal".into(),
    };
    let waiting = waiting_for("Track.flac", vec![file("track")]);
    let mut test = InspectorTest::open(waiting).await;
    test.handle.sync().replies.lock().unwrap().outbox = Err(refusal.clone());

    test.view
        .input("Open the restore sheet", |window| window.click("storage-waiting-upload-action"));
    assert!(test.view.input.visual.debug_bounds("sheet").is_some());

    let line = test.view.app.host.line.clone();
    line.hold("retry_outbox");
    test.view.input("Retry the upload", |window| window.click("restore-file-retry"));
    assert_eq!(line.calls().iter().filter(|call| call.name == "retry_outbox").count(), 1);
    // The inspector behind the sheet has a Cancel of its own, which stops the upload.
    let sheet = test.view.input.visual.debug_bounds("sheet").expect("the sheet is open");
    assert!(!enabled_within(&mut test.view.input, "Cancel", sheet));

    // The sheet waits for the retry's answer.
    test.view.input("Press Escape during a retry", |window| window.shortcut("escape"));
    assert!(test.view.input.visual.debug_bounds("sheet").is_some());

    test.counted_delivery("The file no longer waits", inspector(Vec::new(), vec![file("track")]));
    assert!(test.view.input.visual.debug_bounds("sheet").is_none());

    test.view
        .counted(WorkBudget::discrete("Show the failed retry"), |_| line.release("retry_outbox"));

    test.view.input.activate_accessibility();
    let expected = refusal.display_error(&english()).expect("a refusal has a line").line;
    let message = test.view.input.alert_message().expect("the failed retry shows an alert");
    assert_eq!(message, format!("Could not retry the upload: {expected}"));
    test.finish();
}

#[gpui::test]
async fn notice_names_the_reads_waiting_file(_cx: &mut TestAppContext) {
    // The upload's step names no file, so only the read's own field does.
    let waiting = BridgeStorageInspector {
        waiting_file: Some("Track.flac".into()),
        ..inspector(vec![upload(None)], vec![file("track")])
    };
    let mut test = InspectorTest::open(waiting).await;
    assert!(test.view.paints("Track.flac is no longer where you imported it from."));
    test.finish();
}

/// The sheet names the file the upload waits for now, which changes when one file is put back
/// while another is still gone.
#[gpui::test]
async fn the_sheet_names_the_file_that_waits_now(_cx: &mut TestAppContext) {
    let waiting = waiting_for("Track.flac", vec![file("track")]);
    let mut test = InspectorTest::open(waiting).await;
    test.view
        .input("Open the restore sheet", |window| window.click("storage-waiting-upload-action"));
    test.counted_delivery("Another file waits", waiting_for("Other.flac", vec![file("track")]));
    test.view.input.activate_accessibility();
    let tree = test.view.input.tree().to_string();
    assert!(tree.contains("Other.flac is no longer where you imported it from."), "{tree}");
    assert!(!tree.contains("Track.flac is no longer"), "{tree}");
    test.finish();
}
