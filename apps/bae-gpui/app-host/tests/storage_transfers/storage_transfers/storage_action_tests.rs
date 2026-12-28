//! The actions on releases' files, opened from a test host's window.

use std::path::{Path, PathBuf};

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, path_bytes, BridgeError, BridgeErrorCategory,
    BridgeRefusedUpload, BridgeReleaseStorageAction, BridgeUploadReleasesOutcome,
};
use bae_gpui_fake_core::RecordedCall;
use bae_gpui_services::file_panels::{FilePanel, FilePanelError};
use gpui::TestAppContext;

use crate::{
    storage_action_stage::{ids, named, Actions},
    test_strings::english,
};

const OUTPUTS: &[&str] = &["enqueue_export", "enqueue_release_save"];

fn output(name: &str, release: &str, folder: &str, preset: Option<&str>) -> RecordedCall {
    let folder = path_bytes(Path::new(folder));
    let arguments = match preset {
        Some(preset) => format!("{release}, {folder:?}, {preset}"),
        None => format!("{release}, {folder:?}"),
    };
    RecordedCall::new(name, &arguments)
}

fn panel_from(folder: Option<&str>) -> String {
    format!("{:?}", FilePanel::output_directory(folder.map(PathBuf::from)))
}

#[gpui::test]
async fn refused_release_of_a_batch_shows_its_reason(_cx: &mut TestAppContext) {
    let refused = |release_id: &str, title: &str, category, detail| BridgeRefusedUpload {
        release_id: release_id.into(),
        album_title: Some(title.into()),
        error: BridgeError::diagnostic(category, detail),
    };
    let mut actions = Actions::open(|_, editor| {
        editor.upload = Some(Ok(BridgeUploadReleasesOutcome {
            release_ids: Vec::new(),
            refusals: vec![
                refused(
                    "a",
                    "Low Tide Hours",
                    BridgeErrorCategory::Config,
                    "Another device has a file of the release",
                ),
                refused(
                    "b",
                    "Paper Lanterns",
                    BridgeErrorCategory::Database,
                    "The release has no files",
                ),
            ],
        }));
    })
    .await;
    let selected = actions.selected(&["a", "b"], BridgeReleaseStorageAction::Upload);
    actions.run_on(BridgeReleaseStorageAction::Upload, selected.targets());
    assert!(actions.calls(&["upload_releases"]).is_empty());
    actions.stage.input("Confirm the move", |window| window.click("alert-answer-0"));
    // One call moves the releases core can, and names the ones it refused.
    assert_eq!(
        actions.calls(&["upload_releases"]),
        [RecordedCall::new("upload_releases", r#"["a", "b"]"#)]
    );
    let shown = actions.shown_error().unwrap();
    assert_eq!(
        shown.line,
        "Low Tide Hours: Something went wrong with your settings.\n\
         Paper Lanterns: Something went wrong reading your library."
    );
    assert_eq!(
        shown.detail.as_deref(),
        Some("Another device has a file of the release\n\nThe release has no files")
    );
    drop(selected);
    actions.finish();
}

#[gpui::test]
async fn cancelled_move_to_cloud_moves_nothing(_cx: &mut TestAppContext) {
    let mut actions = Actions::open(|_, _| {}).await;
    actions.run(BridgeReleaseStorageAction::Upload, "a", "Low Tide Hours");
    actions.stage.input("Cancel the move", |window| window.click("alert-answer-1"));
    assert!(actions.calls(&["upload_releases"]).is_empty());
    actions.finish();
}

#[gpui::test]
async fn pins_the_selection_in_one_call(_cx: &mut TestAppContext) {
    let mut actions = Actions::open(|_, _| {}).await;
    actions.library.answer_downloads(|answers| answers.pin = Some(Ok(())));
    let selected = actions.selected(&["a", "b"], BridgeReleaseStorageAction::Pin);
    actions.run_on(BridgeReleaseStorageAction::Pin, selected.targets());
    assert_eq!(
        actions.calls(&["queue_pin_releases"]),
        [RecordedCall::new("queue_pin_releases", r#"["a", "b"]"#)]
    );
    drop(selected);
    actions.finish();
}

#[gpui::test]
async fn move_to_this_computer_asks_for_one_folder(_cx: &mut TestAppContext) {
    let mut actions = Actions::open(|_, _| {}).await;
    let selected = actions.selected(&["a", "b"], BridgeReleaseStorageAction::MoveToThisDevice);
    actions.run_on(BridgeReleaseStorageAction::MoveToThisDevice, selected.targets());
    assert_eq!(actions.panel(), format!("{:?}", FilePanel::directory(None)));
    actions.answer_panel(None);
    assert!(actions.calls(&["move_releases_to_this_device"]).is_empty());

    actions.run_on(BridgeReleaseStorageAction::MoveToThisDevice, selected.targets());
    actions.answer_panel(Some("/music".into()));
    let folder = path_bytes(Path::new("/music"));
    assert_eq!(
        actions.calls(&["move_releases_to_this_device"]),
        [RecordedCall::new("move_releases_to_this_device", &format!(r#"["a", "b"], {folder:?}"#))]
    );
    drop(selected);
    actions.finish();
}

#[gpui::test]
async fn cancelled_folder_panel_sends_no_call(_cx: &mut TestAppContext) {
    let mut actions = Actions::open(|_, _| {}).await;
    let runner = actions.runner.clone();
    actions.stage.update("Export", move |_, window, cx| {
        runner.export(named("a", "Low Tide Hours"), window, cx)
    });
    actions.answer_panel(None);
    assert!(actions.calls(OUTPUTS).is_empty());
    assert!(actions.error().is_none());
    actions.finish();
}

#[gpui::test]
async fn a_failed_panel_shows_its_error(_cx: &mut TestAppContext) {
    let mut actions = Actions::open(|_, _| {}).await;
    let runner = actions.runner.clone();
    actions.stage.update("Export", move |_, window, cx| {
        runner.export(named("a", "Low Tide Hours"), window, cx);
    });
    let failure = FilePanelError::Portal("no portal answers".into());
    let line = failure.localized_line(&english());
    actions.fail_panel(failure);
    assert_eq!(actions.error(), line);
    assert!(actions.calls(OUTPUTS).is_empty());
    actions.finish();
}

#[gpui::test]
async fn second_export_starts_in_the_first_ones_folder(_cx: &mut TestAppContext) {
    let mut actions = Actions::open(|_, _| {}).await;
    let selected = actions.selected(&["a", "b"], BridgeReleaseStorageAction::Pin);
    let runner = actions.runner.clone();
    let targets = selected.targets();
    actions.stage.update("Export", move |_, window, cx| runner.export(targets, window, cx));
    assert_eq!(actions.panel(), panel_from(None));
    actions.answer_panel(Some("/exports".into()));
    assert_eq!(
        actions.calls(OUTPUTS),
        [
            output("enqueue_export", "a", "/exports", None),
            output("enqueue_export", "b", "/exports", None)
        ]
    );

    let runner = actions.runner.clone();
    actions.stage.update("Export again", move |_, window, cx| {
        runner.export(named("c", "Low Tide Hours"), window, cx);
    });
    assert_eq!(actions.panel(), panel_from(Some("/exports")));
    actions.answer_panel(None);
    drop(selected);
    actions.finish();
}

#[gpui::test]
async fn folder_that_cannot_be_saved_shows_why_and_still_exports(_cx: &mut TestAppContext) {
    let mut actions = Actions::open(|_, _| {}).await;
    actions.block_output_folder();
    let runner = actions.runner.clone();
    actions.stage.update("Export", move |_, window, cx| {
        runner.export(named("a", "Low Tide Hours"), window, cx);
    });
    actions.answer_panel(Some("/exports".into()));
    assert_eq!(actions.calls(OUTPUTS), [output("enqueue_export", "a", "/exports", None)]);
    assert!(actions.error().is_some());
    actions.finish();
}

#[gpui::test]
async fn release_save_chooses_a_format_then_a_folder(_cx: &mut TestAppContext) {
    let mut actions = Actions::open(|_, _| {}).await;
    let selected = actions.selected(&["a", "b"], BridgeReleaseStorageAction::Pin);
    let runner = actions.runner.clone();
    let targets = selected.targets();
    actions.stage.update("Save as", move |_, window, cx| runner.save_as(targets, window, cx));
    assert!(actions.no_panel());
    actions.stage.input("Continue", |window| window.click("release-save-continue"));
    assert_eq!(actions.panel(), panel_from(None));
    actions.answer_panel(None);
    // The sheet stays, and saves nothing.
    assert!(actions.calls(OUTPUTS).is_empty());
    actions.stage.input("Continue again", |window| window.click("release-save-continue"));
    actions.answer_panel(Some("/saves".into()));
    assert_eq!(
        actions.calls(OUTPUTS),
        [
            output("enqueue_release_save", "a", "/saves", Some("b")),
            output("enqueue_release_save", "b", "/saves", Some("b"))
        ]
    );
    // The sheet has closed, and the folder is the next export's.
    let runner = actions.runner.clone();
    actions.stage.update("Export", move |_, window, cx| {
        runner.export(named("c", "Low Tide Hours"), window, cx)
    });
    assert_eq!(actions.panel(), panel_from(Some("/saves")));
    actions.answer_panel(None);
    drop(selected);
    actions.finish();
}

#[gpui::test]
async fn cancels_each_releases_transition(_cx: &mut TestAppContext) {
    let mut actions = Actions::open(|_, _| {}).await;
    let runner = actions.runner.clone();
    actions.stage.update("Cancel transitions", move |_, window, cx| {
        runner.cancel_transitions(ids(&["a", "b"]), window, cx);
    });
    assert_eq!(
        actions.calls(&["cancel_release_transition"]),
        [
            RecordedCall::new("cancel_release_transition", "a"),
            RecordedCall::new("cancel_release_transition", "b")
        ]
    );
    actions.finish();
}

/// The line a confirmed action that core ran on no release shows.
const RAN_ON_NOTHING: Option<&str> =
    Some("Nothing changed. This action no longer applies to what you chose.");

/// A storage runner whose core finds that each release stopped offering its move.
async fn open_actions_that_run_on_nothing() -> Actions {
    Actions::open(|_, editor| editor.runs_on_nothing = true).await
}

#[gpui::test]
async fn a_move_to_cloud_that_ran_on_no_release_says_so(_cx: &mut TestAppContext) {
    let mut actions = open_actions_that_run_on_nothing().await;
    actions.run(BridgeReleaseStorageAction::Upload, "a", "Low Tide Hours");
    actions.stage.input("Confirm the move", |window| window.click("alert-answer-0"));
    assert_eq!(actions.error().as_deref(), RAN_ON_NOTHING);
    actions.finish();
}

#[gpui::test]
async fn an_unpin_that_ran_on_no_release_says_so(_cx: &mut TestAppContext) {
    let mut actions = Actions::open(|library, _| library.unpin_runs_on_nothing = true).await;
    actions.library.answer_downloads(|answers| answers.unpin = Some(Ok(())));
    actions.run(BridgeReleaseStorageAction::Unpin, "a", "Low Tide Hours");
    actions.stage.input("Unpin", |window| window.click("alert-answer-0"));
    assert_eq!(actions.error().as_deref(), RAN_ON_NOTHING);
    actions.finish();
}

#[gpui::test]
async fn a_move_to_this_device_that_ran_on_no_release_says_so(_cx: &mut TestAppContext) {
    let mut actions = open_actions_that_run_on_nothing().await;
    actions.run(BridgeReleaseStorageAction::MoveToThisDevice, "a", "Low Tide Hours");
    actions.answer_panel(Some("/music".into()));
    assert_eq!(actions.error().as_deref(), RAN_ON_NOTHING);
    actions.finish();
}
