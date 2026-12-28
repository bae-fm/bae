//! While the document viewer or the folder's lightbox is open, a screen reader and Tab reach only
//! what it has.

use bae_gpui_app_host::{folder_fixtures::FIRST, stage, FakeApp};
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::theme::GpuiWindowTheme;
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton,
};
use bae_gpui_document_viewer::GpuiDocumentViewer;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_test_support::test_strings::english;
use gpui::{div, IntoElement, ParentElement, TestAppContext};

use super::section_stage::SectionStage;

/// Tabs round the layer, and checks that each control the keys reach is named `inside`.
fn assert_tab_stays_inside(window: &mut HarnessWindow, inside: &str) {
    for _ in 0..4 {
        window.shortcut("tab");
        assert_eq!(window.focused_aria()["label"].as_str(), Some(inside));
    }
}

/// Checks that the layer named `name` is modal to a screen reader, which then reaches no control
/// of the window under it.
fn assert_modal(window: &mut HarnessWindow, name: &str) {
    let dialog = window.accessible_node("Dialog", name);
    assert_eq!(dialog["aria"]["modal"], true, "{dialog}");
}

#[gpui::test]
async fn document(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let handles = app
        .cx
        .clone()
        .update(|cx| [cx.focus_handle().tab_stop(true), cx.focus_handle().tab_stop(true)]);
    let (mut window, stack) = stage::stacked(&app, move |_, _, cx| {
        let theme = stage::theme();
        let buttons = [("under-one", "Under one"), ("under-two", "Under two")];
        let buttons = buttons.into_iter().zip(&handles).map(|((id, label), handle)| {
            let control = Control::new(id, label, handle);
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(control, theme, ButtonAction::Press, |_, _| {}, cx)
        });
        div().children(buttons).into_any_element()
    })
    .await;
    window.visual.update(|window, cx| {
        let strings = english().into_entity(cx);
        let theme = GpuiWindowTheme::fixed(stage::theme(), cx);
        let done = std::rc::Rc::new(|_: &mut gpui::Window, _: &mut gpui::App| {});
        GpuiDocumentViewer::present(
            &stack,
            "rip.log".into(),
            "Log".into(),
            done,
            strings,
            theme,
            window,
            cx,
        );
    });
    window.activate_accessibility();
    app.cx.run_until_parked();

    assert_modal(&mut window, "rip.log");
    assert_tab_stays_inside(&mut window, "Done");
    window.visual.update(|window, _| window.remove_window());
}

#[gpui::test]
async fn folder_lightbox(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::showing_a_draft("Northern Sound").await;
    stage.window.click("import-image-button-cover.jpg");
    stage.settle();
    stage.show_folder_images(FIRST);
    stage.window.activate_accessibility();
    stage.settle();

    assert_modal(&mut stage.window, "cover.jpg");
    assert_tab_stays_inside(&mut stage.window, "Close");
    stage.finish();
}
