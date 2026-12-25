//! The sheet that renames the library, over the main window.

use bae_gpui_bae_kit::{
    BridgeError, BridgePlaybackPauseReason, BridgePlaybackValueState, BridgeSideHeading,
    BridgeSidePausePrompt,
};
use bae_gpui_bae_kit_services::LibrarySessionHandle;
use bae_gpui_fake_core::{fake_current_track, FakeBridgeHost, FakeLibrary};
use bae_gpui_work_budgets::{self as budgets, WorkBudget};
use gpui::TestAppContext;

use super::second_library;
use crate::FakeApp;

const NAME_FIELD: &str = "library-rename-name";

/// *Rename library…*, as the menu bar asks for it.
fn rename_library(app: &mut FakeApp) {
    let budget = budgets::rename_library_opens("Open Rename library");
    app.counted(budget, |app| {
        app.root.update(&mut app.cx, |root, window, cx| root.rename_library(window, cx)).unwrap();
    });
    assert!(app.window.visual.debug_bounds(NAME_FIELD).is_some(), "the sheet opens");
}

fn sheet_is_up(app: &mut FakeApp) -> bool {
    app.window.visual.debug_bounds(NAME_FIELD).is_some()
}

fn card_is_up(app: &mut FakeApp) -> bool {
    app.window.visual.debug_bounds("side-pause").is_some()
}

/// Core says side A ended, which asks the person what to do next.
fn end_side_a(app: &mut FakeApp) {
    let prompt = BridgeSidePausePrompt {
        id: "pause-1".into(),
        ended: BridgeSideHeading::Sided { side_letter: "A".into() },
        countdown: None,
    };
    app.host.libraries[0].publish_playback(BridgePlaybackValueState::Paused {
        track: fake_current_track("track-1"),
        reason: BridgePlaybackPauseReason::SideEnded { prompt },
    });
    app.settle().unwrap();
}

fn calls(app: &FakeApp, name: &str) -> usize {
    app.host.line.calls().iter().filter(|call| call.name == name).count()
}

#[gpui::test]
async fn rename_library_stays_closed(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().expect("the library opens");
    rename_library(&mut app);
    app.window.type_text("M");
    app.settle().unwrap();

    app.interaction(budgets::companion_key("Cancel Rename library"), |window| {
        window.shortcut("escape");
    });
    assert!(!sheet_is_up(&mut app));

    app.interaction(budgets::companion_key("Move the keys on"), |window| window.shortcut("tab"));
    assert!(!sheet_is_up(&mut app));
    assert_eq!(calls(&app, "rename_library"), 0);
    app.finish();
}

#[gpui::test]
async fn rename_reads_the_libraries_again(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().expect("the library opens");
    rename_library(&mut app);
    app.window.type_text("Renamed");
    app.settle().unwrap();
    let reads = calls(&app, "list_libraries");

    let budget = WorkBudget::discrete("Save the library's new name");
    app.interaction(budget, |window| window.shortcut("enter"));

    assert_eq!(calls(&app, "rename_library"), 1);
    assert_eq!(calls(&app, "list_libraries"), reads + 1);
    assert_open_library_lists(&mut app, "Renamed");
    app.finish();
}

/// A sync pass applies a rename after core has answered it, and applies other computers' renames.
#[gpui::test]
async fn a_name_that_a_sync_applies_reads_the_libraries_again(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().expect("the library opens");
    let reads = calls(&app, "list_libraries");

    let settings = app.host.opened_library().settings();
    settings.personal.publish_library_name(Ok("Synced".into()));
    app.settle().unwrap();

    assert_eq!(calls(&app, "list_libraries"), reads + 1);
    assert_open_library_lists(&mut app, "Synced");
    app.finish();
}

/// Opens *File ▸ Open Library* in the window that never left the front, finds `name` there and
/// closes the menus.
fn assert_open_library_lists(app: &mut FakeApp, name: &str) {
    app.counted(WorkBudget::discrete("Open a menu of the bar"), |app| {
        app.window.click("menu-title-1")
    });
    app.window.type_text("open");
    app.settle().unwrap();
    app.counted(WorkBudget::discrete("Open a submenu"), |app| app.window.shortcut("right"));
    let painted = app.window.painted_words();
    assert!(painted.iter().any(|words| words == name), "{painted:?}");
    app.window.shortcut("escape");
    app.window.shortcut("escape");
    app.settle().unwrap();
}

#[gpui::test]
async fn renaming_goes_on_after_the_library_closes(_cx: &mut TestAppContext) {
    let refusal = BridgeError::config("Test refusal");
    let mut library = FakeLibrary::new("library-1");
    library.rename = Err(refusal);
    let mut app = FakeApp::open(FakeBridgeHost::with_library(library)).await;
    app.settle().expect("the library opens");
    rename_library(&mut app);
    app.window.type_text("Music");
    app.settle().unwrap();
    app.host.line.hold("rename_library");
    app.window.click("library-rename-commit");
    app.cx.run_until_parked();
    assert_eq!(calls(&app, "rename_library"), 1);
    // The button is painted before its label.
    let painted = app.window.painted_semantics();
    let cancel = painted.iter().find(|(semantics, _)| semantics.label.as_deref() == Some("Cancel"));
    let cancel_is_on = cancel.expect("the sheet draws Cancel").0.enabled;
    assert!(!cancel_is_on, "Cancel stayed on while the name saved");

    app.root.update(&mut app.cx, |root, _, cx| root.close_library(cx)).unwrap();
    app.cx.run_until_parked();
    assert!(!sheet_is_up(&mut app), "Rename library stayed up while its library closed");
    app.host.line.release("rename_library");
    app.settle().unwrap();

    let shown = app.shown_error_detail().expect("the failure shows");
    assert_eq!(shown, "Test refusal");
    let painted = app.window.painted_words();
    assert!(painted.iter().any(|words| words == "Save\u{a0}failed"), "{painted:?}");
    app.window.shortcut("enter");
    app.settle().unwrap();
    assert_eq!(app.shown_error_detail(), None);
    app.finish();
}

#[gpui::test]
async fn rename_library_closes_with_a_replaced_library(_cx: &mut TestAppContext) {
    let mut host = FakeBridgeHost::device_with_a_library();
    host.libraries.push(std::sync::Arc::new(second_library()));
    let mut app = FakeApp::open(host).await;
    app.settle().expect("the library opens");
    rename_library(&mut app);

    let budget = budgets::library_replaced("Open a library under Rename library");
    app.counted(budget, |app| app.switch_library("library-2"));

    assert!(!sheet_is_up(&mut app), "the replaced library's Rename library stayed up");
    assert_eq!(calls(&app, "close_library"), 1);
    app.finish();
}

#[gpui::test]
async fn the_side_pause_card_stays_when_a_save_closes_the_sheet_under_it(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().expect("the library opens");
    rename_library(&mut app);
    app.window.type_text("Music");
    app.settle().unwrap();
    app.host.line.hold("rename_library");
    app.window.click("library-rename-commit");
    app.cx.run_until_parked();
    end_side_a(&mut app);
    assert!(card_is_up(&mut app), "the card opens over the sheet");

    app.host.line.release("rename_library");
    app.settle().unwrap();
    assert!(!sheet_is_up(&mut app), "the save closes Rename library");
    assert!(card_is_up(&mut app), "the card went with the sheet under it");

    app.interaction(budgets::WorkBudget::discrete("Play the next side"), |window| {
        window.click("side-pause-play")
    });
    assert!(!card_is_up(&mut app));
    assert_eq!(calls(&app, "resume"), 1);
    app.finish();
}

/// *Rename library…* opens once its read of the name answers, which can be after a side ended.
#[gpui::test]
async fn a_sheet_over_the_side_pause_card_stays_when_the_pause_ends(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().expect("the library opens");
    end_side_a(&mut app);
    rename_library(&mut app);

    app.host.libraries[0].publish_playback(BridgePlaybackValueState::Stopped);
    app.settle().unwrap();
    assert!(!card_is_up(&mut app), "the card goes with its pause");
    assert!(sheet_is_up(&mut app), "Rename library went with the card under it");
    app.finish();
}
