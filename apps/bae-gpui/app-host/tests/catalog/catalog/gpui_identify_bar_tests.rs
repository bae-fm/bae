//! Each control of the identify bar runs its own command, and Tab reaches the controls in the
//! order they read.

use std::rc::Rc;

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::BridgeImportDestination;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_release_editing::{
    GpuiIdentifyBar, GpuiImportDestination, IdentifyBarEnd, ImportAction, ImportCommit,
    ReleaseMetadataCommand,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{div, px, IntoElement, ParentElement, Styled, TestAppContext};

use crate::{
    stage::stacked,
    stage::{close, theme, Asked},
    test_strings::english,
    FakeApp,
};

/// An import's bar in a window that can open its menus.
async fn bar(app: &FakeApp, asked: &Asked) -> HarnessWindow {
    let asked = asked.clone();
    let strings = english();
    let (window, _) = stacked(app, move |stack, window, cx| {
        let commands = asked.clone();
        let destination = window
            .use_keyed_state("destination-focus", cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let bar = GpuiIdentifyBar {
            id: "identify-bar".into(),
            identify_enabled: true,
            reading: None,
            automatic: Rc::new(asked.press("automatic")),
            search: Rc::new(asked.press("search")),
            metadata: Rc::new(move |command, window, cx| {
                let what = match command {
                    ReleaseMetadataCommand::ResetToFileMetadata => "reset",
                    ReleaseMetadataCommand::ClearMetadata => "clear",
                };
                commands.press(what)(window, cx)
            }),
            stack: stack.clone(),
            end: IdentifyBarEnd::Import(ImportCommit {
                untitled_tracks: 0,
                destination: Some(GpuiImportDestination {
                    control: GpuiImportDestination::control("import-to", &destination, &strings),
                    destination: BridgeImportDestination::ThisDevice,
                    stack: stack.clone(),
                    select: Rc::new(|_, _, _| {}),
                }),
                action: Some(ImportAction {
                    retry: false,
                    enabled: true,
                    import: Rc::new(asked.press("import")),
                }),
            }),
            theme: theme(),
        }
        .element(&strings, window, cx);
        div().w(px(700.)).child(bar).into_any_element()
    })
    .await;
    window
}

/// A press of the bar's button `id` runs the command `what` and no other.
async fn press_runs(id: &'static str, what: &'static str) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(ViewWorkCounter::install);
    let asked = Asked::default();
    let mut window = bar(&app, &asked).await;
    counter.take();

    window.click(id);
    app.cx.run_until_parked();
    WorkBudget::discrete("Press a control of the bar").check(&counter.take()).unwrap();
    assert_eq!(asked.take(), [what]);
    close(window);
    app.finish();
}

#[gpui::test]
async fn automatic_runs_its_command(_cx: &mut TestAppContext) {
    press_runs("identify-bar-automatic", "automatic").await;
}

#[gpui::test]
async fn search_runs_its_command(_cx: &mut TestAppContext) {
    press_runs("identify-bar-search", "search").await;
}

#[gpui::test]
async fn import_runs_its_command(_cx: &mut TestAppContext) {
    press_runs("identify-bar-import", "import").await;
}

#[gpui::test]
async fn the_metadata_menu_runs_the_picked_command(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(ViewWorkCounter::install);
    let asked = Asked::default();
    let mut window = bar(&app, &asked).await;
    counter.take();

    window.click("identify-bar-metadata");
    app.cx.run_until_parked();
    WorkBudget::discrete("Open the Metadata menu").check(&counter.take()).unwrap();
    window.click("menu-line-1");
    app.cx.run_until_parked();
    WorkBudget::discrete("Clear the metadata").check(&counter.take()).unwrap();
    assert_eq!(asked.take(), ["clear"]);
    close(window);
    app.finish();
}

#[gpui::test]
async fn tab_reaches_the_controls_in_order(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let mut window = bar(&app, &Asked::default()).await;
    window.activate_accessibility();
    app.cx.run_until_parked();
    let mut order = Vec::new();
    for step in 0..5 {
        match step {
            // Nothing has focus yet, so no element takes a Tab keystroke.
            0 => window.visual.update(|window, cx| window.focus_next(cx)),
            _ => window.shortcut("tab"),
        }
        app.cx.run_until_parked();
        let tree = window.tree();
        let focused = &tree["nodes"][tree["gpui_focus"].as_str().unwrap()]["aria"];
        order.push(format!("{} {}", focused["role"], focused["label"]));
    }
    assert_eq!(
        order,
        [
            r#""Button" "Automatic""#,
            r#""Button" "Search""#,
            r#""Button" "Metadata""#,
            r#""ComboBox" "Import to""#,
            r#""Button" "Import""#,
        ]
    );
    close(window);
    app.finish();
}
