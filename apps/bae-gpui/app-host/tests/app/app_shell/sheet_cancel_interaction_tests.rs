//! The sheet that renames the library, over the main window.

use bae_gpui_bae_kit::BridgeError;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_work_budgets as budgets;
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
