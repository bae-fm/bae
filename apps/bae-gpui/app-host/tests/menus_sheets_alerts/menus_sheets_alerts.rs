mod error_order;
mod layers;
mod menus;
mod stage;

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::theme::GpuiTheme;
use bae_gpui_bae_kit_views::{
    control::Control, focus, view_work_counter::ViewWorkCounter, AlertButtonRole, GpuiAlert,
    GpuiAlertButton,
};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, AppContext, Context, FocusHandle, IntoElement, ParentElement, Render, Styled,
    TestAppContext, Window, WindowHandle,
};

use crate::FakeApp;

struct AlertFixture {
    root: FocusHandle,
    first: FocusHandle,
    cancel: FocusHandle,
    role: AlertButtonRole,
    label: &'static str,
    answers: Vec<&'static str>,
}

impl Render for AlertFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let answer = cx.listener(|fixture, _: &(), _, _| fixture.answers.push("answer"));
        let cancel = cx.listener(|fixture, _: &(), _, _| fixture.answers.push("cancel"));
        let alert = GpuiAlert {
            theme: GpuiTheme::resolve(Default::default(), window.appearance()),
            title: "Error".into(),
            message: Some("Something went wrong.".into()),
            details: None,
            suppression: None,
            actions: vec![
                GpuiAlertButton::new(
                    Control::new("test-answer", self.label, &self.first),
                    self.role,
                    move |window, cx| answer(&(), window, cx),
                ),
                GpuiAlertButton::new(
                    Control::new("test-cancel", "Cancel", &self.cancel),
                    AlertButtonRole::Cancel,
                    move |window, cx| cancel(&(), window, cx),
                ),
            ],
            bundled_fonts: true,
            dimmed: false,
        };
        ViewWorkCounter::root(
            focus::window_root(div().size_full().relative().child(alert), &self.root),
            cx,
        )
    }
}

async fn open_alert(
    app: &FakeApp,
    role: AlertButtonRole,
    label: &'static str,
) -> (WindowHandle<AlertFixture>, HarnessWindow, ViewWorkCounter) {
    let (counter, opening) = app.cx.update(|cx| {
        let counter = ViewWorkCounter::install(cx);
        let opening = cx.open_window(Default::default(), move |window, cx| {
            cx.new(|cx| {
                let first = cx.focus_handle();
                window.focus(&first, cx);
                AlertFixture {
                    root: cx.focus_handle(),
                    first,
                    cancel: cx.focus_handle(),
                    role,
                    label,
                    answers: Vec::new(),
                }
            })
        });
        (counter, opening)
    });
    app.cx.run_until_parked();
    let handle = opening.await.unwrap();
    let mut window = HarnessWindow::new(handle.into(), &app.cx);
    window.set_viewport();
    app.settle().unwrap();
    counter.take();
    (handle, window, counter)
}

#[gpui::test]
async fn the_alert_holds_its_words(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (handle, mut window, counter) = open_alert(&app, AlertButtonRole::Action, "OK").await;
    let panel = window.visual.debug_bounds("alert").unwrap();
    let ok = window.visual.debug_bounds("test-answer").unwrap();
    let cancel = window.visual.debug_bounds("test-cancel").unwrap();
    assert!(panel.contains(&ok.center()));
    assert!(ok.center().x > cancel.center().x);

    window.shortcut("enter");
    app.settle().unwrap();
    WorkBudget::discrete("Accept the alert").check(&counter.take()).unwrap();
    assert_eq!(app.cx.read(|cx| handle.read(cx).unwrap().answers.clone()), ["answer"]);

    window.activate_accessibility();
    app.settle().unwrap();
    WorkBudget::discrete("Activate the accessibility tree")
        .allow_draws(1, "GPUI exposes the visible alert to the reader")
        .check(&counter.take())
        .unwrap();
    let tree = window.tree();
    let nodes = tree["nodes"].as_object().unwrap();
    assert!(
        nodes.values().any(|node| {
            node["aria"]["role"] == "AlertDialog"
                && node["aria"]["label"] == "Error"
                && node["aria"]["description"] == "Something went wrong."
        }),
        "{tree}"
    );
    window.click_accessible("DefaultButton", "OK", "test-answer");
    app.settle().unwrap();
    WorkBudget::discrete("Press the accessible alert action").check(&counter.take()).unwrap();
    assert_eq!(app.cx.read(|cx| handle.read(cx).unwrap().answers.clone()), ["answer", "answer"]);
    window.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn return_presses_the_default_from_cancel(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (handle, mut window, counter) = open_alert(&app, AlertButtonRole::Action, "OK").await;
    window.shortcut("tab");
    app.settle().unwrap();
    counter.take();

    window.shortcut("enter");
    app.settle().unwrap();
    WorkBudget::discrete("Press Return on Cancel").check(&counter.take()).unwrap();
    assert_eq!(app.cx.read(|cx| handle.read(cx).unwrap().answers.clone()), ["answer"]);
    window.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn destructive_default_does_not_answer_on_return(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (handle, mut window, counter) =
        open_alert(&app, AlertButtonRole::Destructive, "Remove from this computer").await;
    let first = window.visual.debug_bounds("test-answer").unwrap();
    let cancel = window.visual.debug_bounds("test-cancel").unwrap();
    assert_eq!(first.size.width, cancel.size.width);
    assert!(first.center().y < cancel.center().y);

    window.shortcut("enter");
    app.settle().unwrap();
    WorkBudget::discrete("Press Return with a destructive first action")
        .check(&counter.take())
        .unwrap();
    assert!(app.cx.read(|cx| handle.read(cx).unwrap().answers.is_empty()));

    window.shortcut("escape");
    app.settle().unwrap();
    WorkBudget::discrete("Cancel the alert").check(&counter.take()).unwrap();
    assert_eq!(app.cx.read(|cx| handle.read(cx).unwrap().answers.clone()), ["cancel"]);
    app.settle().unwrap();
    assert!(counter.take().is_empty());
    window.visual.update(|window, _| window.remove_window());
    app.finish();
}
