//! The release editor's documents and pictures: a click opens each, and Done closes the
//! document.

use bae_gpui_bae_kit::{BridgeCoverKey, BridgeError, BridgeErrorCategory};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, size, TestAppContext};

use super::document_part::{document, open, DOCUMENT};
use super::host::EditorHost;
use crate::component_window::ComponentWindow;

type Fixture = ComponentWindow<EditorHost<super::document_part::Documents>>;

/// Clicks the log's row, which reads the document and shows it.
fn open_log(fixture: &mut Fixture) {
    let budget = WorkBudget::discrete("Open the log")
        .allow_draws(3, "the press, the release, and the document once read");
    fixture.counted(budget, |window| window.click("release-file-rip.log"));
}

#[gpui::test]
async fn opens_release_document(_cx: &mut TestAppContext) {
    let mut fixture = open(false).await;
    fixture.input.visual.simulate_resize(size(px(900.), px(700.)));
    fixture.app.settle().unwrap();
    assert!(!fixture.shows("sheet"));

    open_log(&mut fixture);

    assert_eq!(document(&fixture), Some(("rip.log".into(), DOCUMENT.into())));
    assert!(fixture.shows("sheet"));
    assert_eq!(fixture.calls("read_release_document"), ["release, rip.log"]);
    fixture.input.activate_accessibility();
    fixture.app.settle().unwrap();
    fixture.input.accessible_node("Dialog", "rip.log");
    fixture.input.accessible_node("Button", "Done");
    let tree = fixture.input.tree();
    let focused = tree["gpui_focus"].as_str().expect("an element has the keys");
    assert_eq!(tree["nodes"][focused]["aria"]["label"], "Done");
    fixture.finish();
}

#[gpui::test]
async fn escape_closes_release_document(_cx: &mut TestAppContext) {
    let mut fixture = open(false).await;
    fixture.input.visual.simulate_resize(size(px(900.), px(700.)));
    fixture.app.settle().unwrap();
    open_log(&mut fixture);

    fixture.input("Escape", |window| window.shortcut("escape"));

    assert_eq!(document(&fixture), None);
    assert!(!fixture.shows("sheet"));
    fixture.finish();
}

#[gpui::test]
async fn a_failed_document_read_says_why(_cx: &mut TestAppContext) {
    let mut fixture = open(false).await;
    let view = fixture.window;
    let (alert, answer) = fixture.app.cx.read(|cx| {
        let part = view.read(cx).expect("the window is open").part.read(cx);
        (part.alert.clone(), part.answer.clone())
    });
    *answer.borrow_mut() = Err(BridgeError::Diagnostic {
        category: BridgeErrorCategory::DatabaseBusy,
        detail: "busy".into(),
    });

    fixture.input("Open the log", |window| window.click("release-file-rip.log"));

    assert_eq!(
        fixture.shown_error(&alert).as_deref(),
        Some("Could not read rip.log: Something went wrong reading your library.")
    );
    assert_eq!(document(&fixture), None);
    assert!(!fixture.shows("sheet"));
    fixture.finish();
}

#[gpui::test]
async fn closes_release_document(_cx: &mut TestAppContext) {
    let mut fixture = open(false).await;
    fixture.input.visual.simulate_resize(size(px(900.), px(700.)));
    fixture.app.settle().unwrap();
    open_log(&mut fixture);

    fixture.input("Done", |window| window.click("document-done"));

    assert_eq!(document(&fixture), None);
    assert!(!fixture.shows("sheet"));
    assert!(fixture.shows("release-file-rip.log"));
    assert_eq!(fixture.calls("read_release_document").len(), 1);
    fixture.finish();
}

#[gpui::test]
async fn opens_image_from_editor(_cx: &mut TestAppContext) {
    let mut fixture = open(true).await;

    fixture.input("Open a picture", |window| window.click("import-image-button-back"));

    let view = fixture.window;
    let opened = fixture
        .app
        .cx
        .read(|cx| view.read(cx).unwrap().part.read(cx).opened_images.borrow().clone());
    assert_eq!(opened, [BridgeCoverKey::File { file_id: "back".into() }]);
    fixture.input.activate_accessibility();
    fixture.app.settle().unwrap();
    fixture.input.accessible_node("Button", "back.png");
    fixture.finish();
}
