//! The person pins, unpins, moves or saves a release from its Storage sheet.

use std::path::PathBuf;

use bae_gpui_bae_kit::{
    BridgeDownloadEntryStep, BridgeError, BridgeErrorCategory, BridgeMoveFailure,
    BridgeReleaseDownloadStatus, BridgeReleaseStorageAction, BridgeReleaseStorageBand,
    BridgeReleaseStorageState, BridgeStorageRowStatus,
};
use bae_gpui_services::file_panels::FilePanel;
use bae_gpui_work_budgets::{storage_sheet_press, WorkBudget};
use gpui::TestAppContext;

use super::storage_sheet_stage::{band, Sheet};
use crate::storage_fixtures::missing_original;

const RELEASES: &str = r#"["release-1"]"#;

const CLOUD: BridgeReleaseStorageState = BridgeReleaseStorageState::InStorage { pinned: false };
const PINNED: BridgeReleaseStorageState = BridgeReleaseStorageState::InStorage { pinned: true };
const LOCAL: BridgeReleaseStorageState = BridgeReleaseStorageState::OnOneDevice;

/// A release in the cloud whose pin stands at `status`.
fn pin_standing_at(status: BridgeReleaseDownloadStatus) -> BridgeReleaseStorageBand {
    BridgeReleaseStorageBand {
        download_status: Some(status),
        ..band(CLOUD, &[BridgeReleaseStorageAction::Pin])
    }
}

/// A release in the cloud whose pin waits its turn.
fn pin_queued() -> BridgeReleaseStorageBand {
    let step = BridgeDownloadEntryStep::Queued;
    let change = Some(BridgeStorageRowStatus::Pinning { step });
    BridgeReleaseStorageBand { change, ..pin_standing_at(BridgeReleaseDownloadStatus::Queued) }
}

#[gpui::test]
async fn pin_queues_the_release(_cx: &mut TestAppContext) {
    let mut sheet = Sheet::open(band(CLOUD, &[BridgeReleaseStorageAction::Pin])).await;
    sheet.actions.library.answer_downloads(|answers| answers.pin = Some(Ok(())));
    sheet.click("Press Pin", "storage-pin");
    assert_eq!(sheet.arguments("queue_pin_releases"), [RELEASES]);
    sheet.answer_band(Some(pin_queued()));
    assert!(sheet.shows("storage-cancel-pinning"));
    assert!(sheet.words().iter().any(|word| word == "Queued to pin"));
    sheet.finish();
}

#[gpui::test]
async fn cancel_pinning_ends_the_queued_pin(_cx: &mut TestAppContext) {
    let mut sheet = Sheet::open(pin_queued()).await;
    sheet.actions.library.answer_downloads(|answers| answers.cancel = Some(Ok(())));
    sheet.click("Press Cancel pinning", "storage-cancel-pinning");
    assert_eq!(sheet.arguments("cancel_download"), ["release-1"]);
    sheet.answer_band(Some(band(CLOUD, &[BridgeReleaseStorageAction::Pin])));
    assert!(sheet.shows("storage-pin"));
    sheet.finish();
}

#[gpui::test]
async fn retry_asks_again_for_a_pin_that_waits_for_an_original(_cx: &mut TestAppContext) {
    let original = missing_original();
    let waiting = BridgeReleaseStorageBand {
        change: Some(BridgeStorageRowStatus::WaitingToPin { original: original.clone() }),
        ..pin_standing_at(BridgeReleaseDownloadStatus::Waiting { original })
    };
    let mut sheet = Sheet::open(waiting).await;
    let words = sheet.words();
    for shown in ["Waiting to pin", "01 Harbor Lights.flac is missing on Studio Mac."] {
        let shows = |word: &String| word.replace('\u{a0}', " ") == shown;
        assert!(words.iter().any(shows), "{shown}: {words:?}");
    }
    // The notice alone shows the state, so no chip repeats it.
    assert!(!words.iter().any(|word| word == "Waiting"), "{words:?}");
    sheet.actions.library.answer_downloads(|answers| answers.retry = Some(Ok(())));
    sheet.click("Press Retry", "storage-pin-waiting-action");
    assert_eq!(sheet.arguments("retry_download"), ["release-1"]);
    sheet.answer_band(Some(pin_queued()));
    assert!(!sheet.shows("storage-pin-waiting-action"));
    assert!(sheet.words().iter().any(|word| word == "Queued to pin"));
    sheet.finish();
}

#[gpui::test]
async fn unpin_asks_first(_cx: &mut TestAppContext) {
    let mut sheet = Sheet::open(band(PINNED, &[BridgeReleaseStorageAction::Unpin])).await;
    sheet.click("Press Unpin", "storage-unpin");
    assert!(sheet.arguments("unpin_releases").is_empty());
    let words = sheet.words();
    // The title keeps the album's words on one line.
    assert!(words.iter().any(|word| word == "Unpin Low Tide\u{a0}Hours?"), "{words:?}");
    sheet.finish();
}

#[gpui::test]
async fn move_to_cloud_asks_first(_cx: &mut TestAppContext) {
    let mut sheet = Sheet::open(band(LOCAL, &[BridgeReleaseStorageAction::Upload])).await;
    sheet.click("Press Move to cloud", "storage-move-to-cloud");
    assert!(sheet.arguments("upload_releases").is_empty());
    assert!(sheet.shows("alert-answer-0"));
    sheet.finish();
}

#[gpui::test]
async fn cancel_upload_in_the_sheet_ends_the_move(_cx: &mut TestAppContext) {
    let changed = "01 Harbor Lights.flac".to_owned();
    let move_failure = Some(BridgeMoveFailure { changed, detail: None });
    let failed = BridgeReleaseStorageBand { move_failure, ..band(LOCAL, &[]) };
    let mut sheet = Sheet::open(failed).await;
    let words = sheet.words();
    assert!(words.iter().any(|word| word == "Could not move to the cloud"), "{words:?}");
    assert!(!sheet.shows("storage-move-to-cloud"));
    sheet.click("Press Cancel upload", "storage-upload-failed-action");
    assert_eq!(sheet.arguments("cancel_release_transition"), ["release-1"]);
    sheet.answer_band(Some(band(LOCAL, &[BridgeReleaseStorageAction::Upload])));
    assert!(sheet.shows("storage-move-to-cloud"));
    sheet.finish();
}

#[gpui::test]
async fn unpin_on_the_question_unpins(_cx: &mut TestAppContext) {
    let mut sheet = Sheet::open(band(PINNED, &[BridgeReleaseStorageAction::Unpin])).await;
    sheet.actions.library.answer_downloads(|answers| answers.unpin = Some(Ok(())));
    sheet.click("Press Unpin", "storage-unpin");
    sheet.click("Confirm the unpin", "alert-answer-0");
    assert!(!sheet.shows("alert-answer-0"), "the question is still open");
    assert_eq!(sheet.arguments("unpin_releases"), [RELEASES]);
    sheet.answer_band(Some(band(CLOUD, &[BridgeReleaseStorageAction::Pin])));
    assert!(sheet.shows("storage-pin"));
    sheet.finish();
}

#[gpui::test]
async fn move_to_cloud_on_the_question_moves(_cx: &mut TestAppContext) {
    let mut sheet = Sheet::open(band(LOCAL, &[BridgeReleaseStorageAction::Upload])).await;
    sheet.click("Press Move to cloud", "storage-move-to-cloud");
    sheet.click("Confirm the move", "alert-answer-0");
    assert!(!sheet.shows("alert-answer-0"), "the question is still open");
    assert_eq!(sheet.arguments("upload_releases"), [RELEASES]);
    let actions = [BridgeReleaseStorageAction::Pin, BridgeReleaseStorageAction::MoveToThisDevice];
    sheet.answer_band(Some(band(CLOUD, &actions)));
    assert!(sheet.shows("storage-pin"));
    sheet.finish();
}

#[gpui::test]
async fn details_shows_why_the_pin_failed(_cx: &mut TestAppContext) {
    let cause = "No space left on device (os error 28)";
    let error = BridgeError::diagnostic(BridgeErrorCategory::DiskFull, cause);
    let failed = BridgeReleaseDownloadStatus::Failed { error };
    let mut sheet = Sheet::open(pin_standing_at(failed)).await;
    sheet.click("Show a failed pin's details", "storage-pin-failed-details");
    let causes = format!("There is no space left. Free up some space.\n{cause}");
    // The alert keeps the last two words of each line together with a no-break space.
    let words = sheet.words();
    assert!(words.iter().any(|words| words.replace('\u{a0}', " ") == causes), "{words:?}");
    sheet.finish();
}

#[gpui::test]
async fn pin_retries_the_failed_pin(_cx: &mut TestAppContext) {
    let error = BridgeError::diagnostic(BridgeErrorCategory::Internal, "The download stopped");
    let failed = BridgeReleaseDownloadStatus::Failed { error };
    let mut sheet = Sheet::open(pin_standing_at(failed)).await;
    sheet.actions.library.answer_downloads(|answers| answers.pin = Some(Ok(())));
    assert!(sheet.words().iter().any(|word| word == "Could not pin"));
    sheet.click("Press Pin", "storage-pin");
    assert_eq!(sheet.arguments("queue_pin_releases"), [RELEASES]);
    sheet.answer_band(Some(pin_queued()));
    assert!(sheet.shows("storage-cancel-pinning"));
    sheet.finish();
}

#[gpui::test]
async fn move_to_this_mac_asks_for_a_folder(_cx: &mut TestAppContext) {
    let actions = [BridgeReleaseStorageAction::MoveToThisDevice];
    let mut sheet = Sheet::open(band(CLOUD, &actions)).await;
    sheet.click("Press Move to This computer", "storage-move-to-this-device");
    assert_eq!(sheet.actions.panel(), format!("{:?}", FilePanel::<PathBuf>::directory(None)));
    assert!(sheet.arguments("move_releases_to_this_device").is_empty());
    sheet.finish();
}

#[gpui::test]
async fn export_in_the_storage_sheet_asks_for_a_folder(_cx: &mut TestAppContext) {
    let mut sheet = Sheet::open(band(LOCAL, &[])).await;
    sheet.click("Press Export", "storage-export");
    let panel = FilePanel::<PathBuf>::output_directory(None);
    assert_eq!(sheet.actions.panel(), format!("{panel:?}"));
    sheet.finish();
}

#[gpui::test]
async fn save_as_in_the_storage_sheet_asks_in_which_format(_cx: &mut TestAppContext) {
    let mut sheet = Sheet::open(band(LOCAL, &[])).await;
    sheet.actions.stage.counted(storage_sheet_press("Press Save as"), |window| {
        window.click("storage-save-as");
    });
    let words = sheet.words();
    assert!(words.iter().any(|word| word == "Car"), "{words:?}");
    sheet.finish();
}

#[gpui::test]
async fn closing_the_sheet_leaves_the_move_running(_cx: &mut TestAppContext) {
    let refused = BridgeError::config("The cloud refused the move");
    let answer = refused.clone();
    let mut sheet = Sheet::open_with(
        band(LOCAL, &[BridgeReleaseStorageAction::Upload]),
        Vec::new(),
        |editor| editor.upload = Some(Err(answer)),
    )
    .await;
    sheet.click("Press Move to cloud", "storage-move-to-cloud");
    let budget = WorkBudget::discrete("Confirm the move and close the sheet")
        .allow_draws(5, "GPUI draws each press, each release and the failure's alert");
    sheet.actions.stage.counted(budget, |window| {
        window.click("alert-answer-0");
        window.click("storage-done");
    });
    assert_eq!(sheet.arguments("upload_releases"), [RELEASES]);
    assert!(!sheet.shows("storage-done"));
    assert!(sheet.actions.error().is_some(), "the move's failure shows after the sheet closed");
    sheet.finish();
}
