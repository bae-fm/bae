use std::rc::Rc;

use bae_gpui_bae_kit::strings::Strings;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_library_kit::{
    GpuiLibraryRow, LibraryRowAction, LibraryRowFace, LibraryRowPicture, LibraryRowPlace,
    LibraryRowPress, LibraryRowShown,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{div, px, IntoElement, Modifiers, ParentElement, Styled, TestAppContext};
use serde_json::Value;

use crate::{
    notices_rows_steps::{close, stage, theme, Asked},
    test_strings::english,
    FakeApp,
};

/// A window with one row of an artist with no picture, whose presses `asked` records.
async fn row_window(
    app: &FakeApp,
    chip: Option<&'static str>,
    selected: bool,
    action: fn(LibraryRowPress) -> LibraryRowAction,
    asked: &Asked,
) -> bae_gpui_app_test_support::HarnessWindow {
    let asked = asked.clone();
    let strings: Rc<Strings> = Rc::new(english());
    stage(app, move |window, cx| {
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        let press = LibraryRowPress {
            perform: Rc::new(asked.press("pressed")),
            focus: focus.read(cx).clone(),
        };
        let shown = LibraryRowShown {
            picture: LibraryRowPicture::Cover(None),
            title: "Mara Quill".into(),
            subtitle: Some("Low Tide Hours".into()),
            chip: chip.map(Into::into),
            action: action(press),
            hover: false,
            selected,
            dropping: false,
        };
        let row = GpuiLibraryRow {
            id: "row".into(),
            face: LibraryRowFace::Shown(shown),
            place: LibraryRowPlace::List,
        }
        .element(
            theme(),
            &strings,
            |_, _, style, _, cx| style.face(None, None, cx),
            window,
            cx,
        );
        div().w(px(360.)).child(row).into_any_element()
    })
    .await
}

/// The role and name of each node below the root, in the order a screen reader reads them.
fn read(tree: &Value) -> Vec<(String, String)> {
    fn walk(tree: &Value, node: &Value, read: &mut Vec<(String, String)>) {
        for child in node["children"].as_array().into_iter().flatten() {
            let child = &tree["nodes"][child.as_str().expect("a child has an id")];
            let aria = &child["aria"];
            let name = aria["value"].as_str().or_else(|| aria["label"].as_str());
            read.push((
                aria["role"].as_str().unwrap_or_default().into(),
                name.unwrap_or_default().into(),
            ));
            walk(tree, child, read);
        }
    }
    let mut nodes = Vec::new();
    let root = tree["root"].as_str().expect("the tree has a root");
    walk(tree, &tree["nodes"][root], &mut nodes);
    nodes
}

#[gpui::test]
async fn a_row_that_opens_is_one_button(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let asked = Asked::default();
    let mut window = row_window(&app, Some("New"), true, LibraryRowAction::Opens, &asked).await;

    window.activate_accessibility();
    app.cx.run_until_parked();
    let tree = window.tree();
    let buttons: Vec<_> = read(&tree).into_iter().filter(|(role, _)| role == "Button").collect();
    assert_eq!(buttons, [("Button".into(), "Mara Quill, New, Low Tide Hours".into())]);

    app.counted(WorkBudget::discrete("Open the row"), |_| window.click("row"));
    assert_eq!(asked.take(), ["pressed"]);
    close(window);
    app.finish();
}

#[gpui::test]
async fn a_row_with_a_remove_button_reads_its_words_then_the_button(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let asked = Asked::default();
    let mut window = row_window(&app, Some("New"), false, LibraryRowAction::Removes, &asked).await;

    window.activate_accessibility();
    app.cx.run_until_parked();
    let read = read(&window.tree());
    let group = read.iter().position(|(role, _)| role == "Group").expect("the row is a group");
    let named: Vec<_> =
        read[group..].iter().filter(|(_, name)| !name.is_empty()).cloned().collect();
    assert_eq!(
        named,
        [
            ("Group".into(), "Mara Quill, New, Low Tide Hours".into()),
            ("Button".into(), "Remove Mara Quill".into()),
        ]
    );

    // The row's words open nothing.
    let (_, title) =
        window.painted_texts().into_iter().find(|(text, _)| text == "Mara Quill").expect("a title");
    app.counted(WorkBudget::discrete("Press the row's words"), |_| {
        window.visual.simulate_click(title.center(), Modifiers::none())
    });
    assert!(asked.take().is_empty());
    app.counted(WorkBudget::discrete("Remove the row"), |_| window.click("row-remove"));
    assert_eq!(asked.take(), ["pressed"]);
    close(window);
    app.finish();
}
