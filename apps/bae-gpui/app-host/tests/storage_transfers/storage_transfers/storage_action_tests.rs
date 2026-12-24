//! The actions on releases' files, opened from a test host's window.

use std::path::{Path, PathBuf};

use bae_gpui_bae_kit::{
    path_bytes, BridgeError, BridgeReleaseStorageAction, BridgeUploadBatchFailure,
    BridgeUploadReleasesOutcome,
};
use bae_gpui_fake_core::RecordedCall;
use bae_gpui_services::{file_panels::FilePanel, settings_navigation::SettingsPage};
use gpui::TestAppContext;

use super::storage_action_stage::{ids, named, Actions};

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
    let refused = BridgeError::config("Another device has a file of the release");
    let failure = refused.clone();
    let mut actions = Actions::open(|_, editor| {
        editor.upload = Some(Ok(BridgeUploadReleasesOutcome::Partial {
            receipt: None,
            failure: BridgeUploadBatchFailure { release_ids: ids(&["b"]), error: failure },
        }));
    })
    .await;
    let selected = actions.selected(&["a", "b"], BridgeReleaseStorageAction::Upload);
    actions.run_on(BridgeReleaseStorageAction::Upload, selected.targets());
    assert!(actions.calls(&["upload_releases"]).is_empty());
    actions.accept_prompt("Confirm the move", "alert-answer-0", &selected);
    // One call moves the releases core can, and names the one it refused.
    assert_eq!(
        actions.calls(&["upload_releases"]),
        [RecordedCall::new("upload_releases", r#"["a", "b"]"#)]
    );
    let strings = actions.stage.window;
    let line = actions
        .stage
        .app
        .cx
        .update(|cx| {
            strings.update(cx, |stage, _, cx| {
                bae_gpui_bae_kit::bridge_words::LocalizedFailure::localized_line(
                    &refused,
                    stage.strings.read(cx),
                )
            })
        })
        .unwrap();
    assert_eq!(actions.error(), line);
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
    actions.answer_panel_for("/music", &selected);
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
    actions.answer_panel_for("/exports", &selected);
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
    actions.answer_panel_for("/saves", &selected);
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
async fn edit_formats_opens_settings_at_save_as(_cx: &mut TestAppContext) {
    let mut actions = Actions::open(|_, _| {}).await;
    let runner = actions.runner.clone();
    actions.stage.update("Save as", move |_, window, cx| {
        runner.save_as(named("a", "Low Tide Hours"), window, cx)
    });
    let budget = |label| {
        bae_gpui_work_budgets::WorkBudget::discrete(label)
            .allow_draws(3, "GPUI draws the press, the release and each answer")
    };
    actions.stage.counted(budget("Open the formats"), |window| window.click("save-format"));
    actions.stage.counted(budget("Choose Edit formats"), |window| window.click("menu-line-3"));
    let selected = actions.stage.app.cx.update(|cx| actions.settings.read(cx).selected_page());
    assert_eq!(selected, SettingsPage::SaveAs);
    assert_eq!(actions.opened_settings.get(), 1);
    actions.stage.input("Cancel", |window| window.click("release-save-cancel"));
    assert!(actions.calls(OUTPUTS).is_empty());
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

#[gpui::test]
async fn accepted_prompt_acts_on_the_releases_the_list_still_has(_cx: &mut TestAppContext) {
    let mut actions = Actions::open(|_, _| {}).await;
    let selected = actions.selected(&["rel-1", "rel-2"], BridgeReleaseStorageAction::Upload);
    actions.run_on(BridgeReleaseStorageAction::Upload, selected.targets());
    let line = actions.stage.app.host.line.clone();
    actions.stage.input("Confirm the move", |window| {
        window.click("alert-answer-0");
        // Core reads the selection again before the move, and one release has left the list.
        assert!(line.calls().iter().all(|call| call.name != "upload_releases"));
        selected.answer_holding(&["rel-2"]);
    });
    assert_eq!(
        actions.calls(&["upload_releases"]),
        [RecordedCall::new("upload_releases", r#"["rel-2"]"#)]
    );
    drop(selected);
    actions.finish();
}
